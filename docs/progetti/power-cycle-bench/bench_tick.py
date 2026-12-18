# Power-cycle bench: the state machine, one step every 500 ms.
# Source: docs/progetti/power-cycle-bench/bench_tick.py (build.py puts it in project.yaml).
#
# Port of PowerSupplyCycleTool. One cycle:
#   setup -> (power on) -> wait pre_check_s -> ping -> [wait step_s -> modbus]
#   -> without SSH: wait step_s -> power_off -> wait poweroff_s -> setup
#   -> with SSH:    wait step_s -> ssh -> [wait step_s -> rev_modbus] -> wait step_s -> rev_ping -> setup
# Differences from the Python tool: the HTTP check has a time limit
# (max_startup_s from the first answer), a device that does not answer stops the
# test or is counted and skipped (stop_on_anomaly), boot_s counts from the power
# on and stops at the first HTTP answer of each device, modbus is checked only on the devices with «Modbus» on, and after a
# runtime start the test is stopped.
#
# The runtime runs this in RestrictedPython: no import, no str.format. The
# script keeps all its steps at the top level, in order, with no def.

N = @N_DUT@
now = now_ms()
ids = ["dut%02d" % (i + 1) for i in range(N)]
log = []

# ── First step after a runtime start ─────────────────────────────────────────
if not state.get("init", False):
    state.set("init", True)
    if tags.read("bench.defaults_done") is not True:
        tags.write("bench.pre_check_s", 120.0)
        tags.write("bench.poweroff_s", 150.0)
        tags.write("bench.max_startup_s", 30.0)
        tags.write("bench.step_s", 5.0)
        tags.write("bench.cycle_start", 0)
        tags.write("bench.use_ssh", False)
        tags.write("bench.modbus_check", True)
        tags.write("bench.stop_on_anomaly", True)
        tags.write("bench.url_template", "http://{ip}/webvisu.htm")
        # @DEFAULT_DEVICES@
        tags.write("bench.defaults_done", True)
        log.append("Default settings written")
    # A persistent instance comes back as one value. Write each setting again:
    # then each leaf has its own good quality, and the sources that read
    # enabled_tag and host_tag accept it.
    for d in ids:
        tags.write(d + "_cfg.ip", tags.read(d + "_cfg.ip") or "")
        tags.write(d + "_cfg.enabled", tags.read(d + "_cfg.enabled") is True)
        tags.write(d + "_cfg.modbus", tags.read(d + "_cfg.modbus") is True)
    state.set("st", "stopped")
    state.set("entered", "")
    tags.write("bench.running", False)
    tags.write("bench.paused", False)
    tags.write("bench.cmd", 0)
    log.append("Runtime started: test stopped")

# ── Settings ─────────────────────────────────────────────────────────────────
pre_s = float(tags.read("bench.pre_check_s") or 0)
off_s = float(tags.read("bench.poweroff_s") or 0)
max_s = float(tags.read("bench.max_startup_s") or 30)
step_s = float(tags.read("bench.step_s") or 0)
use_ssh = tags.read("bench.use_ssh") is True
mb_check = tags.read("bench.modbus_check") is True
stop_on = tags.read("bench.stop_on_anomaly") is True
tmpl = tags.read("bench.url_template") or "http://{ip}/"
cycle = int(tags.read("bench.cycle_count") or 0)

# The URL of each device, from the template.
enabled = []
mb_enabled = []
online_n = 0
for d in ids:
    ip = (tags.read(d + "_cfg.ip") or "").strip()
    url = tmpl.replace("{ip}", ip) if ip else ""
    if (tags.read(d + ".url") or "") != url:
        tags.write(d + ".url", url)
    if ip and tags.read(d + "_cfg.enabled") is True:
        enabled.append(d)
        if tags.read(d + "_cfg.modbus") is True:
            mb_enabled.append(d)
        if tags.read(d + ".online") is True:
            online_n += 1
if tags.read("bench.enabled_count") != len(enabled):
    tags.write("bench.enabled_count", len(enabled))
if tags.read("bench.online_count") != online_n:
    tags.write("bench.online_count", online_n)

st = state.get("st", "stopped")
running = st not in ("stopped", "failed")
paused = tags.read("bench.paused") is True

# ── Commands from the page ───────────────────────────────────────────────────
# result: the outcome of a manual command, shown on the page (bench.cmd_result).
result = None
cmd = int(tags.read("bench.cmd") or 0)
if cmd:
    tags.write("bench.cmd", 0)
    if cmd == 1:
        if running:
            log.append("Start refused: the test runs already")
        elif not enabled:
            log.append("Start refused: no device enabled with an address")
        else:
            cycle = int(tags.read("bench.cycle_start") or 0)
            tags.write("bench.cycle_count", cycle)
            tags.write("bench.anomaly_count", 0)
            tags.write("bench.paused", False)
            paused = False
            state.set("t_start", now)
            st = "setup"
            if tags.read("io.out0") is True:
                # The devices are on already: they must start again before
                # cycle 1, or their counters stay one behind.
                st = "ssh" if use_ssh else "power_off"
                log.append("Power is on: the devices start again before the first cycle")
            state.set("st", st)
            running = True
            tags.write("bench.last_report", "### Test started, cycle count " + str(cycle))
            log.append("Test started with %d devices" % len(enabled))
    elif cmd == 2:
        if running:
            st = "stopped"
            state.set("st", st)
            running = False
            tags.write("bench.cycle_start", cycle)
            log.append("Test stopped at cycle %d" % cycle)
    elif cmd == 3:
        if running:
            paused = not paused
            tags.write("bench.paused", paused)
            log.append("Test paused" if paused else "Test resumed")
    elif cmd == 9:
        # Modbus test: the counter of each device, as its source reads it now.
        if not mb_enabled:
            result = "Test Modbus: nessun dispositivo abilitato con Modbus e un indirizzo"
        else:
            ok = [d for d in mb_enabled if tags.quality(d + ".counter") == "Good"]
            ko = [str(tags.read(d + "_cfg.ip")) for d in mb_enabled if d not in ok]
            result = "Test Modbus: %d su %d rispondono" % (len(ok), len(mb_enabled))
            if ko:
                result = result + ". Nessuna risposta: " + ", ".join(ko)
            # The State column shows it per device, only with the test stopped:
            # during a cycle that column belongs to the state machine.
            if st in ("stopped", "failed"):
                for d in mb_enabled:
                    tags.write(d + ".state", "modbus_ok" if d in ok else "modbus_ko")
                    tags.write(d + ".note", ("letto %s" % tags.read(d + ".counter")) if d in ok else "")
    elif cmd in (4, 5, 6, 7, 8):
        if running and not paused:
            log.append("Manual command refused: pause or stop the test first")
            result = "Comando rifiutato: metti in pausa o ferma il test"
        elif cmd == 4:
            tags.write("io.out0", True)
            log.append("Manual power on")
        elif cmd == 5:
            tags.write("io.out0", False)
            log.append("Manual power off")
        elif cmd == 6:
            tags.write("ssh.run", True)
            # The devices restart: they are not expected before pre_check_s.
            state.set("t_power", now)
            log.append("Manual SSH command")
        else:
            leaf = ".counter" if cmd == 7 else ".time_count"
            bad = []
            sent = []
            for d in mb_enabled:
                # A device that does not answer over Modbus cannot be reset:
                # the write would only wait in the queue of its source.
                if tags.quality(d + leaf) != "Good":
                    bad.append(d)
                    continue
                try:
                    tags.write(d + leaf, 0)
                    sent.append(d)
                except:
                    bad.append(d)
            what = "Power-on counter" if cmd == 7 else "Time counter"
            log.append("%s reset on %d of %d devices%s"
                       % (what, len(mb_enabled) - len(bad), len(mb_enabled),
                          "; failed: " + " ".join([str(tags.read(d + "_cfg.ip")) for d in bad]) if bad else ""))
            if cmd == 7:
                # The bench count follows the devices: the next cycle is 1 on both.
                cycle = 0
                tags.write("bench.cycle_count", 0)
                tags.write("bench.cycle_start", 0)
            if mb_enabled:
                # The result goes on the page after the read-back below: a write
                # that the device did not apply must not look like a success.
                state.set("verify_leaf", leaf)
                state.set("verify_ids", " ".join(sent))
                state.set("verify_bad", " ".join(bad))
                state.set("verify_from", now + 2500)
                state.set("verify_until", now + 8000)
                result = "Azzeramento: verifica in corso su %d dispositivi…" % len(mb_enabled)
            else:
                result = "Azzeramento: nessun dispositivo abilitato con Modbus e un indirizzo"

# ── Read-back after a reset: each counter must read 0 ────────────────────────
vleaf = state.get("verify_leaf", "")
if vleaf and now >= state.get("verify_from", now):
    vids = [d for d in state.get("verify_ids", "").split(" ") if d]
    vbad = [d for d in state.get("verify_bad", "").split(" ") if d]
    pend = [d for d in vids if tags.quality(d + vleaf) != "Good" or int(tags.read(d + vleaf) or 0) != 0]
    if not pend or now >= state.get("verify_until", now):
        ko = vbad + pend
        what = "contatore accensioni" if vleaf == ".counter" else "contatore tempo"
        if ko:
            result = "Azzeramento %s NON riuscito su %d di %d: " % (what, len(ko), len(vids) + len(vbad)) + ", ".join(
                [("%s nessuna risposta Modbus" % tags.read(d + "_cfg.ip")) if tags.quality(d + vleaf) != "Good"
                 else ("%s letto %s" % (tags.read(d + "_cfg.ip"), tags.read(d + vleaf))) for d in ko])
        else:
            result = "Azzeramento %s riuscito su %d dispositivi" % (what, len(vids))
        state.set("verify_leaf", "")
        if st in ("stopped", "failed"):
            for d in vids + vbad:
                tags.write(d + ".state", "reset_ko" if d in ko else "reset_ok")
                tags.write(d + ".note", ("letto %s" % tags.read(d + vleaf))
                           if tags.quality(d + vleaf) == "Good" else "")

# ── Boot time: from the power on to the first HTTP answer ───────────────────
# It runs during the wait before the HTTP check too: boot_s counts the seconds
# while the device starts, and stops at the first good answer.
first_ok = {}
if st in ("wait", "ping") and state.get("armed", False):
    t_on = state.get("t_on", now)
    for d in enabled:
        f = int(tags.read(d + ".first_ok") or 0)
        if f == 0:
            lok = int(tags.read(d + ".last_ok") or 0)
            if tags.read(d + ".online") is True and lok >= t_on:
                f = lok
                tags.write(d + ".first_ok", f)
                tags.write(d + ".boot_s", round((f - t_on) / 1000.0, 1))
                tags.write(d + ".state", "online")
            else:
                live = float(int((now - t_on) / 1000))
                if tags.read(d + ".boot_s") != live:
                    tags.write(d + ".boot_s", live)
        first_ok[d] = f

# ── The state machine ────────────────────────────────────────────────────────
delta = delta_ms()
nxt = None       # next phase
nxt_wait = 0.0   # wait before it, s
fail = ""        # reason of a failure
first = state.get("entered", "") != st
if first:
    state.set("entered", st)

if running and paused:
    # Frozen: the timers move forward with the pause.
    state.set("until", state.get("until", now) + delta)
    state.set("deadline", state.get("deadline", now) + delta)

elif st == "wait":
    if now >= state.get("until", now):
        st = state.get("next", "setup")
        state.set("st", st)
        state.set("entered", "")

elif st == "setup":
    cycle += 1
    tags.write("bench.cycle_count", cycle)
    for d in ids:
        on = d in enabled
        tags.write(d + ".first_ok", 0)
        tags.write(d + ".boot_s", 0.0)
        tags.write(d + ".state", "waiting" if on else "off")
        tags.write(d + ".note", "")
    if not use_ssh or tags.read("io.out0") is not True:
        tags.write("io.out0", True)
    state.set("t_on", now)
    state.set("armed", True)
    log.append("Cycle %d: power on, HTTP check in %d s" % (cycle, pre_s))
    nxt = "ping"
    nxt_wait = pre_s

elif st == "ping":
    if first:
        state.set("deadline", now + max_s * 1000)
        if not use_ssh and tags.read("io.out0") is not True:
            log.append("Warning: output 0 is not on")
    missing = []
    seen = []
    for d in enabled:
        f = first_ok.get(d, 0)
        if f:
            seen.append((f, d))
        else:
            missing.append(d)
    if not missing or now >= state.get("deadline", now):
        state.set("armed", False)
        seen = sorted(seen)
        if seen:
            ip_first = tags.read(seen[0][1] + "_cfg.ip")
            ip_last = tags.read(seen[-1][1] + "_cfg.ip")
            delay = (seen[-1][0] - seen[0][0]) / 1000.0
            boot = max([float(tags.read(x[1] + ".boot_s") or 0) for x in seen])
        else:
            ip_first = "-"
            ip_last = "-"
            delay = 0.0
            boot = 0.0
        miss = " ".join([tags.read(d + "_cfg.ip") or d for d in missing])
        tags.write("bench.last_report", "%d; %s; %s; %.3f; %.1f; %s"
                   % (cycle, ip_first, ip_last, delay, boot, miss))
        if missing:
            for d in missing:
                tags.write(d + ".state", "missing")
            tags.write("bench.anomaly_count", int(tags.read("bench.anomaly_count") or 0) + len(missing))
            log.append("Cycle %d: no answer from %s" % (cycle, miss))
            if stop_on:
                fail = "no answer from " + miss
        else:
            log.append("Cycle %d: all %d answer, delay %.3f s" % (cycle, len(seen), delay))
        if not fail:
            if mb_check and mb_enabled:
                nxt = "modbus"
            elif use_ssh:
                nxt = "ssh"
            else:
                nxt = "power_off"
            nxt_wait = step_s

elif st == "modbus":
    if first:
        state.set("deadline", now + 10000)
    bad = []
    for d in mb_enabled:
        if tags.read(d + ".state") == "missing":
            continue
        v = tags.read(d + ".counter")
        if tags.quality(d + ".counter") != "Good" or v is None or int(v) != cycle:
            bad.append(d)
    if not bad or now >= state.get("deadline", now):
        if bad:
            # Read and expected value of each device; a device that does not
            # answer over Modbus has no value to show.
            txt = "(expected %d) " % cycle + ", ".join(
                [("%s no Modbus answer" % tags.read(d + "_cfg.ip")) if tags.quality(d + ".counter") != "Good"
                 else ("%s read %s" % (tags.read(d + "_cfg.ip"), tags.read(d + ".counter"))) for d in bad])
            for d in bad:
                tags.write(d + ".state", "counter_ko")
                tags.write(d + ".note", ("letto %s, atteso %d" % (tags.read(d + ".counter"), cycle))
                           if tags.quality(d + ".counter") == "Good" else "nessuna risposta")
            tags.write("bench.anomaly_count", int(tags.read("bench.anomaly_count") or 0) + len(bad))
            log.append("Cycle %d: wrong counter %s" % (cycle, txt))
            if stop_on:
                fail = "wrong counter " + txt
        else:
            log.append("Cycle %d: counters OK" % cycle)
        if not fail:
            nxt = "ssh" if use_ssh else "power_off"
            nxt_wait = step_s

elif st == "ssh":
    if first:
        tags.write("ssh.run", True)
        state.set("deadline", now + 30000)
        state.set("ssh_seen", False)
    elif tags.read("ssh.run") is not True or now >= state.get("deadline", now):
        bad = [d for d in enabled if tags.read(d + ".ssh_ok") is not True]
        if bad:
            # A reboot can close the session before the exit status: only a warning.
            # The checks after it say if the device really went down.
            log.append("Cycle %d: SSH status not 0 on %s" % (cycle, " ".join(
                [str(tags.read(d + "_cfg.ip")) for d in bad])))
        else:
            log.append("Cycle %d: SSH command sent" % cycle)
        nxt = "rev_modbus" if (mb_check and mb_enabled) else "rev_ping"
        nxt_wait = step_s

elif st == "rev_modbus":
    if first:
        state.set("deadline", now + 120000)
    up = [d for d in mb_enabled if tags.read(d + ".state") != "missing"
          and tags.quality(d + ".counter") == "Good"]
    if not up:
        log.append("Cycle %d: Modbus silent on all" % cycle)
        nxt = "rev_ping"
        nxt_wait = step_s
    elif now >= state.get("deadline", now):
        log.append("Cycle %d: Modbus still answers on %s" % (cycle, " ".join(up)))
        tags.write("bench.anomaly_count", int(tags.read("bench.anomaly_count") or 0) + len(up))
        if stop_on:
            fail = "Modbus still answers after the restart"
        else:
            nxt = "rev_ping"

elif st == "rev_ping":
    if first:
        state.set("deadline", now + 120000)
    up = [d for d in enabled if tags.read(d + ".online") is True]
    for d in enabled:
        if d not in up and tags.read(d + ".state") == "online":
            tags.write(d + ".state", "down")
    if not up:
        log.append("Cycle %d: all down" % cycle)
        nxt = "setup"
    elif now >= state.get("deadline", now):
        log.append("Cycle %d: still online after the restart: %s" % (cycle, " ".join(up)))
        tags.write("bench.anomaly_count", int(tags.read("bench.anomaly_count") or 0) + len(up))
        if stop_on:
            fail = "devices still online after the restart"
        else:
            nxt = "setup"

elif st == "power_off":
    tags.write("io.out0", False)
    for d in enabled:
        if tags.read(d + ".state") == "online":
            tags.write(d + ".state", "down")
    log.append("Cycle %d: power off, next cycle in %d s" % (cycle, off_s))
    nxt = "setup"
    nxt_wait = off_s

# ── Transitions ──────────────────────────────────────────────────────────────
if fail:
    st = "failed"
    state.set("st", st)
    tags.write("bench.cycle_start", cycle)
    log.append("TEST FAILED at cycle %d: %s" % (cycle, fail))
    state.set("fail", fail)
elif nxt:
    if nxt_wait > 0:
        state.set("until", now + nxt_wait * 1000)
        state.set("next", nxt)
        st = "wait"
    else:
        st = nxt
    state.set("st", st)
    state.set("entered", "")

# ── Modules expected: the expected absence of the Modbus sources ─────────────
# bench.modules_expected is true when the devices must answer: the contactor is
# closed since pre_check_s at least (the time a device needs to start), and no
# SSH restart runs. The sources mb01-mb16 have
# `expected_absence: {tag: bench.modules_expected, when: false}`: while it is
# false they are at rest, and a silent device writes no warning in the log.
# Its tags keep the last value as Uncertain: the Modbus checks look for a Good
# quality, so a device that is silent at rest is still «not answering» for them.
power = tags.read("io.out0") is True
if power and not state.get("power_seen", False):
    state.set("t_power", now)
state.set("power_seen", power)
# Not ready: an SSH restart runs, or a new cycle starts (setup sets t_on in
# this step, and the wait starts again from there).
restarting = st in ("setup", "ssh", "rev_modbus", "rev_ping") or (
    st == "wait" and state.get("next", "") in ("rev_modbus", "rev_ping"))
since = max(state.get("t_power", now), state.get("t_on", 0))
expected = power and not restarting and now - since >= pre_s * 1000
# Write it also when its quality is not Good: the runtime seeds a declared tag
# as Uncertain (false) when the project opens, and a source rests only on a
# Good value. Without this the sources were not at rest after a runtime start
# until the first «expected».
if (tags.read("bench.modules_expected") != expected
        or tags.quality("bench.modules_expected") != "Good"):
    tags.write("bench.modules_expected", expected)

# ── What the page shows ──────────────────────────────────────────────────────
running = st not in ("stopped", "failed")
if tags.read("bench.running") != running:
    tags.write("bench.running", running)
    if not running and paused:
        tags.write("bench.paused", False)
names = {
    "stopped": "Fermo", "failed": "GUASTO", "setup": "Accensione", "ping": "Controllo HTTP",
    "modbus": "Controllo Modbus", "ssh": "Riavvio SSH", "rev_modbus": "Attesa Modbus muto",
    "rev_ping": "Attesa HTTP muto", "power_off": "Spegnimento",
}
left = 0.0
if st == "wait":
    left = max(0.0, (state.get("until", now) - now) / 1000.0)
    label = "Attesa → " + names.get(state.get("next", ""), "")
elif st == "failed":
    label = "GUASTO: " + state.get("fail", "")
else:
    label = names.get(st, st)
    if st in ("ping", "modbus", "rev_modbus", "rev_ping"):
        left = max(0.0, (state.get("deadline", now) - now) / 1000.0)
if running and tags.read("bench.paused") is True:
    label = "In pausa · " + label
if tags.read("bench.state") != label:
    tags.write("bench.state", label)
if tags.read("bench.phase") != st:
    tags.write("bench.phase", st)
tags.write("bench.next_state_s", round(left))
if running:
    tags.write("bench.elapsed_s", round((now - state.get("t_start", now)) / 1000.0))
if result is not None:
    tags.write("bench.cmd_result", result)
    log.append(result)
if log:
    tags.write("bench.log", " | ".join(log))
