# /// script
# requires-python = ">=3.11"
# dependencies = ["pyyaml"]
# ///
"""打印一台 relay 要写进 EasyTier 配置的 peer，以及建议的选路开关。

公网互联仍按 $LOLINET_HOME/state/provision-*.json 里的 EIP 和端口。
nodes.yaml 的 links 再补内网 peer，并带上 cost_ms。
relay 打开 latency_first 之后，代价更低的多跳（例如北京—新加坡—美国）才会压过一跳但更贵的公网。

用法: uv run scripts/relay_config.py --name chen
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path

import yaml

from device_config import NODES, STATE_DIR, q, underlay_peer_lines

NET = NODES["network"]


def relays() -> dict[str, dict]:
    out = {}
    for f in STATE_DIR.glob("provision-*.json"):
        d = json.loads(f.read_text())
        if d.get("role") == "mesh-relay" and d.get("eip"):
            out[d["name"]] = d
    return out


def render(name: str) -> str:
    rs = relays()
    if name not in {r["name"] for r in NODES["relays"]}:
        raise SystemExit(f"节点清单里没有 relay {name}")
    lines = [
        f"# {name} 的 peer。贴进这台已有的配置，替换旧的 [[peer]]。",
        "# 公网地址来自 state/provision-*.json；没有这份文件时只打印专线。",
    ]
    for other in NODES["relays"]:
        if other["name"] == name:
            continue
        info = rs.get(other["name"])
        if not info:
            lines.append(f"# 缺少 {other['name']} 的 provision 文件，公网 peer 没写")
            continue
        port = info["et_port"]
        host = info["eip"]
        lines += [
            "",
            "[[peer]]",
            f"# {other['name']}.{NET['edge_zone']}",
            f"uri = {q(f'tcp://{host}:{port}')}",
            "",
            "[[peer]]",
            f"# {other['name']}.{NET['edge_zone']} udp",
            f"uri = {q(f'udp://{host}:{port}')}",
        ]
    lines += underlay_peer_lines(name, NODES.get("links"))
    lines += ["", "[flags]", "latency_first = true", ""]
    return "\n".join(lines)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--name", required=True)
    args = ap.parse_args()
    print(render(args.name), end="")


if __name__ == "__main__":
    main()
