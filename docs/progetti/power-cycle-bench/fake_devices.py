#!/usr/bin/env python3
"""Fake devices under test for the PowerCycleBench test on a PC (README, «Prova sul PC»).

Each device has an address 127.0.0.<11+n>, an HTTP server on port 8081 and a
Modbus TCP server on port 1502 (holding register 0 = power-on counter,
1 = time counter). The devices follow the tag io.out0 of the runtime: when
it becomes true, each device comes up after its boot time and its counter goes
up by 1; when it becomes false, all go down at once. A device that is down
closes every connection without an answer.

Faults, made and removed while it runs (files in the folder --faults):
  broken-<n>   device n does not come up any more
  stuck-<n>    device n comes up, but its counter does not go up

Usage: fake_devices.py --runtime https://127.0.0.1:7454 --count 3 --faults DIR
"""

from __future__ import annotations

import argparse
import json
import pathlib
import socket
import socketserver
import ssl
import struct
import threading
import time
import urllib.request


class Device:
    def __init__(self, n: int, boot_s: float):
        self.n = n
        self.ip = f"127.0.0.{11 + n}"
        self.boot_s = boot_s
        self.up = False
        self.regs = [0, 0]
        self.lock = threading.Lock()


def read_out0(base: str, ctx: ssl.SSLContext) -> bool | None:
    try:
        with urllib.request.urlopen(f"{base}/api/tags/io.out0", context=ctx, timeout=2) as r:
            return json.loads(r.read()).get("value") is True
    except Exception:
        return None


def http_server(dev: Device) -> None:
    class H(socketserver.BaseRequestHandler):
        def handle(self):
            try:
                self.request.recv(4096)
                if dev.up:
                    body = f"device {dev.n} up, counter {dev.regs[0]}\n".encode()
                    self.request.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: " + str(len(body)).encode()
                                         + b"\r\nConnection: close\r\n\r\n" + body)
            except OSError:
                pass

    socketserver.ThreadingTCPServer.allow_reuse_address = True
    socketserver.ThreadingTCPServer((dev.ip, 8081), H).serve_forever()


def modbus_server(dev: Device) -> None:
    class H(socketserver.BaseRequestHandler):
        def handle(self):
            s = self.request
            s.settimeout(1.0)
            while True:
                if not dev.up:
                    return
                try:
                    head = s.recv(7)
                except socket.timeout:
                    continue
                except OSError:
                    return
                if len(head) < 7:
                    return
                tid, pid, ln, uid = struct.unpack(">HHHB", head)
                pdu = s.recv(ln - 1)
                if not dev.up or not pdu:
                    return
                fc = pdu[0]
                with dev.lock:
                    if fc == 3:
                        addr, qty = struct.unpack(">HH", pdu[1:5])
                        vals = [dev.regs[a] if a < len(dev.regs) else 0 for a in range(addr, addr + qty)]
                        out = bytes([3, 2 * qty]) + b"".join(struct.pack(">H", v) for v in vals)
                    elif fc == 6:
                        addr, val = struct.unpack(">HH", pdu[1:5])
                        if addr < len(dev.regs):
                            dev.regs[addr] = val
                        out = pdu[:5]
                    elif fc == 16:
                        addr, qty, _ = struct.unpack(">HHB", pdu[1:6])
                        for k in range(qty):
                            if addr + k < len(dev.regs):
                                dev.regs[addr + k] = struct.unpack(">H", pdu[6 + 2 * k:8 + 2 * k])[0]
                        out = pdu[:5]
                    else:
                        out = bytes([fc | 0x80, 1])
                s.sendall(struct.pack(">HHHB", tid, pid, len(out) + 1, uid) + out)

    socketserver.ThreadingTCPServer.allow_reuse_address = True
    socketserver.ThreadingTCPServer((dev.ip, 1502), H).serve_forever()


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--runtime", default="https://127.0.0.1:7454")
    ap.add_argument("--count", type=int, default=3)
    ap.add_argument("--faults", default=".")
    a = ap.parse_args()
    faults = pathlib.Path(a.faults)
    ctx = ssl.create_default_context()
    ctx.check_hostname = False
    ctx.verify_mode = ssl.CERT_NONE
    devs = [Device(n, 2.0 + 1.5 * n) for n in range(a.count)]
    for d in devs:
        threading.Thread(target=http_server, args=(d,), daemon=True).start()
        threading.Thread(target=modbus_server, args=(d,), daemon=True).start()
    powered = False
    on_since = 0.0
    t_last = time.time()
    print("fake devices:", ", ".join(d.ip for d in devs), flush=True)
    while True:
        time.sleep(0.2)
        now = time.time()
        p = read_out0(a.runtime, ctx)
        if p is not None and p != powered:
            powered = p
            on_since = now
            print(time.strftime("%H:%M:%S"), "power", "ON" if p else "OFF", flush=True)
            if not p:
                for d in devs:
                    d.up = False
        for d in devs:
            if powered and not d.up and now - on_since >= d.boot_s:
                if (faults / f"broken-{d.n + 1}").exists():
                    continue
                with d.lock:
                    if not (faults / f"stuck-{d.n + 1}").exists():
                        d.regs[0] = (d.regs[0] + 1) & 0xFFFF
                d.up = True
                print(time.strftime("%H:%M:%S"), f"device {d.n + 1} up, counter {d.regs[0]}", flush=True)
            if d.up:
                with d.lock:
                    d.regs[1] = (d.regs[1] + int(now - t_last >= 1)) & 0xFFFF
        if now - t_last >= 1:
            t_last = now


if __name__ == "__main__":
    main()
