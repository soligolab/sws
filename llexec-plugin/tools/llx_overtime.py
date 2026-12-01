#!/usr/bin/env python3
"""Phase 1 measure: while SWS reads, a second client of the bridge watches the
PLC_STATUS of LLExec (I/O cycle duration and real period) and the overtime
events (LLNOTIFY_OVERTIME = 3). Run on the device as `user`.
Usage: llx_overtime.py [seconds]"""
import array, os, socket, struct, sys, time
import xml.etree.ElementTree as ET

secs = float(sys.argv[1]) if len(sys.argv) > 1 else 120
s = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET); s.connect(b"\0sws-llx-0")
seq = 0
def req(t, body=b""):
    global seq; seq += 1; s.send(struct.pack("<HHI", t, 0, seq) + body); return seq
events = {}
def wait(t, q):
    while True:
        m, anc, _, _ = s.recvmsg(65536, socket.CMSG_LEN(4))
        ty = struct.unpack_from("<H", m)[0]
        if ty == 7:
            ev = struct.unpack_from("<I", m, 16)[0]
            if ev: events[ev] = events.get(ev, 0) + 1
            continue
        if ty == t and struct.unpack_from("<I", m, 4)[0] == q: return m, anc
wait(2, req(1, struct.pack("<I", 1)))
m, anc = wait(4, req(3))
fd = struct.unpack("i", anc[0][2][:4])[0]
root = ET.fromstring(os.fdopen(fd, "rb").read())
addr = next(int(v.get("Addr"), 16) for v in root.iter("Var") if v.get("Name") == "SYSPLCSTATUS")
body = struct.pack("<IQI", 1, addr, 20)
dur, per = [], []
end = time.time() + secs
while time.time() < end:
    m, _ = wait(6, req(5, body))
    if struct.unpack_from("<i", m, 8)[0] == 0:
        _, cyc, d, thr, p = struct.unpack_from("<5I", m, 24)
        dur.append(d); per.append(p)
    time.sleep(0.1)
dur.sort(); per.sort()
q = lambda v, f: v[min(len(v) - 1, int(len(v) * f))]
print(f"{len(dur)} samples in {secs:.0f} s; I/O cycle {cyc} us, overtime threshold {thr}")
print(f"cycle duration us: median {q(dur,.5)}, 99% {q(dur,.99)}, max {dur[-1]}")
print(f"real period us:    median {q(per,.5)}, min {per[0]}, max {per[-1]}")
print(f"events: {events or 'none'} (3 = overtime)")
