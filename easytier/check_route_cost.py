#!/usr/bin/env python3
"""验证选路代价补丁（patches/easytier-v2.7.0-route-cost.patch）。

回环上三台开了 latency_first 的节点：
  r1 —— cost 200 —— r3
  r1 —— cost 10 —— r2 —— cost 10 —— r3
r1 到 r3 应走 r2，而不是一跳但代价 200 的直连。
只用标准库。用法: python3 easytier/check_route_cost.py <easytier-core 或 lolinet>
"""
from __future__ import annotations

import json
import os
import secrets
import socket
import subprocess
import sys
import tempfile
import time


def free_port() -> int:
    s = socket.socket()
    s.bind(("127.0.0.1", 0))
    port = s.getsockname()[1]
    s.close()
    return port


def cli(core: str, rpc: int, *args: str):
    exe = os.path.join(os.path.dirname(core), "easytier-cli")
    out = subprocess.run([exe, "-p", f"127.0.0.1:{rpc}", "-o", "json", *args], capture_output=True, text=True, timeout=15)
    try:
        return json.loads(out.stdout or "null")
    except json.JSONDecodeError:
        return None


def write_conf(path: str, hostname: str, ip: str, listen: int, peers: list[tuple[str, int]], secret: str, network: str) -> None:
    lines = [
        f'hostname = "{hostname}"',
        f'ipv4 = "{ip}/24"',
        "dhcp = false",
        f'listeners = ["tcp://127.0.0.1:{listen}", "udp://127.0.0.1:{listen}"]',
        "",
        "[network_identity]",
        f'network_name = "{network}"',
        f'network_secret = "{secret}"',
    ]
    for uri, cost in peers:
        lines += ["", "[[peer]]", f'uri = "{uri}"', f"cost_ms = {cost}"]
    lines += ["", "[flags]", "latency_first = true", "no_tun = true", "bind_device = false", ""]
    open(path, "w").write("\n".join(lines))


def main() -> int:
    core = os.path.abspath(sys.argv[1])
    tmp = tempfile.mkdtemp(prefix="routecost-")
    if not os.path.exists(os.path.join(os.path.dirname(core), "easytier-cli")):
        os.symlink(core, os.path.join(tmp, "easytier-core"))
        os.symlink(core, os.path.join(tmp, "easytier-cli"))
        core = os.path.join(tmp, "easytier-core")

    ports = {n: free_port() for n in ("r1", "r2", "r3")}
    rpc = {n: free_port() for n in ("r1", "r2", "r3")}
    secret, network = secrets.token_hex(8), "routecost-" + secrets.token_hex(3)
    # 直连 r1-r3 代价 200；经 r2 是 10+10
    peers = {
        "r1": [(f"tcp://127.0.0.1:{ports['r2']}", 10), (f"tcp://127.0.0.1:{ports['r3']}", 200)],
        "r2": [(f"tcp://127.0.0.1:{ports['r1']}", 10), (f"tcp://127.0.0.1:{ports['r3']}", 10)],
        "r3": [(f"tcp://127.0.0.1:{ports['r2']}", 10), (f"tcp://127.0.0.1:{ports['r1']}", 200)],
    }
    ips = {"r1": "10.213.0.1", "r2": "10.213.0.2", "r3": "10.213.0.3"}
    procs = []
    try:
        for name in ("r1", "r2", "r3"):
            conf = os.path.join(tmp, f"{name}.toml")
            write_conf(conf, name, ips[name], ports[name], peers[name], secret, network)
            log = open(os.path.join(tmp, f"{name}.log"), "w")
            procs.append(subprocess.Popen(
                [core, "--config-file", conf, "--rpc-portal", f"127.0.0.1:{rpc[name]}"],
                stdout=log, stderr=subprocess.STDOUT,
            ))

        hop = None
        deadline = time.time() + 60
        while time.time() < deadline:
            routes = cli(core, rpc["r1"], "route") or []
            for row in routes:
                if row.get("hostname") == "r3":
                    hop = row.get("next_hop_hostname_lat_first") or row.get("next_hop_hostname")
                    if hop == "r2":
                        print(f"PASS: r1 到 r3 经 {hop}，代价路径压过直连")
                        return 0
            time.sleep(1)
        print("FAIL: r1 到 r3 的下一跳是", hop, "日志在", tmp)
        for name in ("r1", "r2", "r3"):
            print("---", name)
            try:
                print(open(os.path.join(tmp, f"{name}.log"), errors="replace").read()[-1500:])
            except OSError:
                pass
        return 1
    finally:
        for p in procs:
            p.terminate()
        for p in procs:
            try:
                p.wait(5)
            except subprocess.TimeoutExpired:
                p.kill()


if __name__ == "__main__":
    sys.exit(main())
