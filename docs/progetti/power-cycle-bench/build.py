#!/usr/bin/env python3
"""Generator of the SWS project PowerCycleBench (power-cycle test bench on a PLX800).

Plan: docs/plans/2026-12-09-banco-cicli-alimentazione-plx800.md. It is the port of
PowerSupplyCycleTool (Python/Tkinter): the PLX800 switches a contactor with its
output 0, waits until all the devices under test answer HTTP 200, checks the
power-on counter of each device over Modbus, then switches off (or reboots the
devices over SSH) and starts the next cycle.

Run:  python3 docs/progetti/power-cycle-bench/build.py
Output: docs/progetti/power-cycle-bench/project/ (project.yaml, cornici/, synoptics/).
The output is generated: change this file, not the output.
"""

from __future__ import annotations

import pathlib
import shutil

import yaml

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE / "project"

N_DUT = 16
W, H = 1920.0, 1080.0
HEAD = 76.0

# Default addresses: the device list of the Python tool (urls.csv), slots 1-11.
DEFAULT_IPS = [f"192.168.60.{5 + i}" for i in range(11)]
# A slot without an address keeps the Modbus source on a TEST-NET address
# (RFC 5737): it never answers and it is never the local host.
PLACEHOLDER_HOST = "192.0.2.{n}"

BG = "#0f172a"
PANEL = "#1e293b"
TEXT = "#e2e8f0"
MUTED = "#94a3b8"
BLUE = "#2563eb"
GREEN = "#16a34a"
RED = "#dc2626"
AMBER = "#d97706"
GREY = "#475569"


def dut(i: int) -> str:
    """Tag prefix of the device in slot i (0-based)."""
    return f"dut{i + 1:02d}"


# ── Languages ────────────────────────────────────────────────────────────────
# Italian first (the people at the bench), English second. Each text gets a key.

_entries: list[dict] = []
_keys: dict[tuple[str, str], str] = {}


def tr(it: str, en: str) -> str:
    """The placeholder of a text in two languages."""
    k = _keys.get((it, en))
    if k is None:
        k = f"t{len(_keys) + 1:04d}"
        _keys[(it, en)] = k
        _entries.append({"key": k, "values": {"it": it, "en": en}})
    return "{{" + k + "}}"


# ── Tags ─────────────────────────────────────────────────────────────────────

def tag(id_: str, data_type: str, desc: str, **kw) -> dict:
    t = {"id": id_, "description": desc, "data_type": data_type}
    t.update(kw)
    return t


def build_tags() -> list[dict]:
    tags = [
        # Settings: persistent, written from the page «Impostazioni».
        tag("bench.pre_check_s", "float", "Wait after power-on before the HTTP check, s", persistent=True,
            unit="s", decimals=0, write_min_role="Operator"),
        tag("bench.poweroff_s", "float", "Wait with the power off before the next cycle, s", persistent=True,
            unit="s", decimals=0, write_min_role="Operator"),
        tag("bench.max_startup_s", "float", "Time limit for all devices to answer, from the first answer, s",
            persistent=True, unit="s", decimals=0, write_min_role="Operator"),
        tag("bench.step_s", "float", "Wait between two phases of a cycle, s", persistent=True,
            unit="s", decimals=0, write_min_role="Operator"),
        tag("bench.cycle_start", "int", "Power-on count from which the next test starts", persistent=True,
            write_min_role="Operator"),
        tag("bench.use_ssh", "bool", "Restart the devices over SSH instead of switching the power off",
            persistent=True, write_min_role="Operator"),
        tag("bench.modbus_check", "bool", "Check the power-on counter of each device over Modbus",
            persistent=True, write_min_role="Operator"),
        tag("bench.stop_on_anomaly", "bool", "Stop the test at the first anomaly (else count it and continue)",
            persistent=True, write_min_role="Operator"),
        tag("bench.url_template", "string", "URL asked to each device; {ip} is the address", persistent=True,
            write_min_role="Operator"),
        tag("bench.defaults_done", "bool", "The script wrote the default settings once", persistent=True),
        # Counters: persistent.
        tag("bench.cycle_count", "int", "Power-on cycles done", persistent=True),
        tag("bench.anomaly_count", "int", "Devices with an anomaly, summed on all cycles", persistent=True),
        # State, written by the script.
        tag("bench.cmd", "int", "Command from the page: 1 start, 2 stop, 3 pause, 4 power on, 5 power off, "
            "6 SSH, 7 reset counters, 8 reset time, 9 Modbus test; the script puts it back to 0",
            write_min_role="Operator"),
        tag("bench.cmd_result", "string", "Outcome of the last manual command (reset, Modbus test, refused command)"),
        tag("bench.state", "string", "State of the test, as text"),
        tag("bench.phase", "string", "Phase code of the state machine (stopped, wait, ping, modbus, ...)"),
        tag("bench.running", "bool", "The test runs"),
        tag("bench.paused", "bool", "The test is paused"),
        tag("bench.elapsed_s", "float", "Time from the start of the test, s", unit="s"),
        tag("bench.next_state_s", "float", "Time to the next phase or to its time limit, s", unit="s"),
        tag("bench.enabled_count", "int", "Devices enabled"),
        tag("bench.online_count", "int", "Enabled devices that answer HTTP 200"),
        tag("bench.modules_expected", "bool", "The devices must answer: the contactor is closed since "
            "pre_check_s and no SSH restart runs. False = the Modbus sources are at rest (expected absence)"),
        tag("bench.last_report", "string", "Report line of the last cycle", history=True),
        tag("bench.log", "string", "Log of the test", history=True),
        # The contactor and the SSH command.
        tag("io.out0", "bool", "Output 0 of the PLX800: the contactor of the devices under test",
            write_min_role="Admin"),
        tag("ssh.run", "bool", "Write true: the SSH command runs on all enabled devices", write_min_role="Admin"),
    ]
    for i in range(N_DUT):
        d = dut(i)
        n = i + 1
        # Two instances per device: the settings are persistent and change only
        # when somebody edits them; the live values change every second and
        # must not be written to the panel storage.
        tags += [
            {"id": f"{d}_cfg", "description": f"Device {n}: settings", "type_ref": "DutConfig",
             "persistent": True, "write_min_role": "Operator"},
            {"id": d, "description": f"Device {n}: live values", "type_ref": "Dut"},
        ]
    return tags


def member(name: str, data_type: str, desc: str, **kw) -> dict:
    m = {"name": name, "description": desc, "data_type": data_type}
    m.update(kw)
    return m


def build_types() -> list[dict]:
    return [
        {"id": "DutConfig", "description": "Settings of a device under test (persistent)", "members": [
            member("ip", "string", "IP address", write_min_role="Operator"),
            member("enabled", "bool", "In the test", write_min_role="Operator"),
            member("modbus", "bool", "Check its power-on counter over Modbus", write_min_role="Operator"),
        ]},
        {"id": "Dut", "description": "Live values of a device under test", "members": [
            member("url", "string", "URL asked by the HTTP probe (from the template)"),
            member("online", "bool", "Answers HTTP 200"),
            member("last_ok", "datetime", "Time of the last answer 200"),
            member("response_ms", "float", "Duration of the last answer 200", unit="ms", decimals=0),
            member("http_status", "int", "Last HTTP status, 0 = no answer"),
            member("first_ok", "datetime", "First answer 200 in this cycle"),
            member("boot_s", "float", "Time from power-on to the first answer, s", unit="s", decimals=1),
            member("counter", "int", "Power-on counter (holding register 0)", write_min_role="Operator"),
            member("time_count", "int", "Time counter (holding register 1)", write_min_role="Operator"),
            member("state", "string", "off, waiting, online, missing, counter_ko, down, modbus_ok, modbus_ko, "
                   "reset_ok, reset_ko"),
            member("ssh_ok", "bool", "The last SSH command ended with status 0"),
            member("ssh_error", "string", "Why the last SSH command failed"),
            member("note", "string", "Value read, shown next to the state: counter read and expected, or read "
                   "after a test or a reset", history=False),
        ]},
    ]


# ── Sources ──────────────────────────────────────────────────────────────────

def build_sources() -> list[dict]:
    sources = [
        {
            "kind": "plx800_io",
            "id": "io",
            "poll_interval_ms": 100,
            "writes": True,
            "points": [{"tag": "io.out0", "point": "out0"}],
        },
        {
            "kind": "http_probe",
            "id": "probe",
            "poll_interval_ms": 500,
            "timeout_ms": 2000,
            "targets": [
                {
                    "url_tag": f"{dut(i)}.url",
                    "enabled_tag": f"{dut(i)}_cfg.enabled",
                    "online_tag": f"{dut(i)}.online",
                    "last_ok_tag": f"{dut(i)}.last_ok",
                    "response_ms_tag": f"{dut(i)}.response_ms",
                    "http_status_tag": f"{dut(i)}.http_status",
                }
                for i in range(N_DUT)
            ],
        },
        {
            "kind": "ssh_exec",
            "id": "ssh",
            "username": "pixsys",
            "command": "sudo /sbin/reboot",
            "port": 22,
            "timeout_ms": 10000,
            "command_tag": "ssh.run",
            "accept_any_host_key": True,
            "targets": [
                {
                    "host_tag": f"{dut(i)}_cfg.ip",
                    "enabled_tag": f"{dut(i)}_cfg.enabled",
                    "ok_tag": f"{dut(i)}.ssh_ok",
                    "last_error_tag": f"{dut(i)}.ssh_error",
                }
                for i in range(N_DUT)
            ],
        },
    ]
    for i in range(N_DUT):
        d = dut(i)
        host = DEFAULT_IPS[i] if i < len(DEFAULT_IPS) else PLACEHOLDER_HOST.format(n=i + 1)
        sources.append({
            "kind": "modbus_tcp",
            "id": f"mb{i + 1:02d}",
            "host": host,
            "host_tag": f"{d}_cfg.ip",
            "port": 502,
            "unit_id": 1,
            "poll_interval_ms": 1000,
            "reconnect_max_s": 2,
            "registers": [
                {"tag": f"{d}.counter", "address": 0, "formato": "u16"},
                {"tag": f"{d}.time_count", "address": 1, "formato": "u16"},
            ],
            # At rest while the bench does not expect the devices (contactor
            # open, start-up, SSH restart): a silence is not a warning in the
            # log (plan docs/plans/2026-12-17-assenza-prevista-e-code-inverter.md).
            "expected_absence": {"tag": "bench.modules_expected", "when": False},
        })
    return sources


# ── The script ───────────────────────────────────────────────────────────────

SCRIPT = (HERE / "bench_tick.py").read_text(encoding="utf-8")


def build_script() -> dict:
    defaults = "\n".join(
        f"        tags.write('{dut(i)}_cfg.ip', '{DEFAULT_IPS[i] if i < len(DEFAULT_IPS) else ''}')\n"
        f"        tags.write('{dut(i)}_cfg.enabled', {i < len(DEFAULT_IPS)})\n"
        f"        tags.write('{dut(i)}_cfg.modbus', {i < len(DEFAULT_IPS)})"
        for i in range(N_DUT)
    )
    code = SCRIPT.replace("        # @DEFAULT_DEVICES@", defaults).replace("@N_DUT@", str(N_DUT))
    return {
        "id": "bench_tick",
        "enabled": True,
        "trigger": {"kind": "interval", "interval_ms": 500},
        "code": code,
    }


# ── Pages ────────────────────────────────────────────────────────────────────

_ids: set[str] = set()


def oid(base: str) -> str:
    assert base not in _ids, base
    _ids.add(base)
    return base


def text(id_, x, y, w, h, txt, size=18.0, color=TEXT, anchor="start", **kw):
    o = {"id": oid(id_), "type": "text", "x": x, "y": y, "width": w, "height": h, "text": txt,
         "font_size": size, "text_anchor": anchor, "text_wrap": True, "text_valign": "middle", "color": color}
    o.update(kw)
    return o


def value(id_, x, y, w, h, tag_, fmt, size=18.0, color=TEXT, anchor="start"):
    return {"id": oid(id_), "type": "text", "x": x, "y": y, "width": w, "height": h, "tag": tag_,
            "format": fmt, "font_size": size, "text_anchor": anchor, "text_wrap": True, "text_valign": "middle",
            "color": color, "quality_dot": False}


def rect(id_, x, y, w, h, fill=PANEL):
    return {"id": oid(id_), "type": "rect", "x": x, "y": y, "width": w, "height": h, "fill": fill,
            "stroke": "none", "corner_radius": 8.0}


def cmd_button(id_, x, y, w, h, label, code, fill=BLUE, confirm=None):
    o = {"id": oid(id_), "type": "button", "x": x, "y": y, "width": w, "height": h, "label": label,
         "assegnazioni": [{"tag": "bench.cmd", "valore": code}], "fill": fill, "color": "#ffffff",
         "font_size": 20}
    if confirm:
        o["require_confirm"] = True
        o["confirm_message"] = confirm
    return o


def led(id_, x, y, size, tag_, on=GREEN, off=GREY):
    return {"id": oid(id_), "type": "led", "x": x, "y": y, "width": size, "height": size, "tag": tag_,
            "on_color": on, "off_color": off, "font_size": 11, "quality_dot": False}


def checkbox(id_, x, y, w, h, label, tag_):
    return {"id": oid(id_), "type": "checkbox", "x": x, "y": y, "width": w, "height": h, "label": label,
            "tag": tag_, "fill": BLUE, "font_size": 18}


def setpoint(id_, x, y, w, h, label, tag_, lo, hi, step):
    return {"id": oid(id_), "type": "setpoint", "x": x, "y": y, "width": w, "height": h, "label": label,
            "tag": tag_, "min": lo, "max": hi, "step": step, "fill": BLUE, "confirm_fill": "#dd5d21",
            "font_size": 18, "label_font_size": 16, "button_font_size": 18}


def text_field(id_, x, y, w, h, tag_):
    """A one-cell writable table: the text input of the web engine."""
    return {"id": oid(id_), "type": "table", "x": x, "y": y, "width": w, "height": h,
            "table_columns": ["value"], "table_rows": [{"label": "", "tag": tag_, "writable": True}],
            "bg_color": PANEL, "font_size": 18}


DUT_STATES = [
    ("off", tr("escluso", "excluded"), GREY),
    ("waiting", tr("attesa", "waiting"), AMBER),
    ("online", tr("in linea", "online"), GREEN),
    ("missing", tr("non risponde", "no answer"), RED),
    ("counter_ko", tr("contatore errato", "wrong counter"), RED),
    ("down", tr("spento", "down"), "#64748b"),
    # Written by «Test Modbus» and by the read-back after a reset, with the test stopped.
    ("modbus_ok", tr("modbus ok", "modbus ok"), BLUE),
    ("modbus_ko", tr("modbus assente", "no Modbus"), RED),
    ("reset_ok", tr("azzerato", "reset"), BLUE),
    ("reset_ko", tr("non azzerato", "not reset"), RED),
]


def dut_state_lamp(id_, x, y, w, h, tag_):
    return {"id": oid(id_), "type": "state_lamp", "x": x, "y": y, "width": w, "height": h, "tag": tag_,
            "text_list_entries": [{"value": v, "label": l, "color": c} for v, l, c in DUT_STATES],
            "text_list_default_color": GREY, "font_size": 16, "quality_dot": False}


def page(id_, it, en, objects):
    return {"id": id_, "name": tr(it, en), "width": W, "height": H, "background": BG, "objects": objects}


def page_bench() -> dict:
    o = []
    # Left column: commands and counters.
    o.append(rect("bg_cmd", 30, HEAD + 20, 600, 960))
    o.append(text("h_cmd", 50, HEAD + 30, 560, 40, tr("Comandi", "Commands"), size=22, color=MUTED))
    o += [
        cmd_button("b_start", 50, HEAD + 80, 270, 64, tr("▶ Avvia", "▶ Start"), 1, fill=GREEN),
        cmd_button("b_stop", 340, HEAD + 80, 270, 64, tr("■ Ferma", "■ Stop"), 2, fill=RED),
        cmd_button("b_pause", 50, HEAD + 160, 270, 64, tr("Pausa / riprendi", "Pause / resume"), 3,
                   fill=AMBER),
        cmd_button("b_ssh", 340, HEAD + 160, 270, 64, tr("Riavvio SSH", "SSH restart"), 6,
                   confirm=tr("Riavviare via SSH tutti i dispositivi abilitati?",
                              "Restart all the enabled devices over SSH?")),
        cmd_button("b_on", 50, HEAD + 240, 270, 64, tr("Accendi", "Power on"), 4),
        cmd_button("b_off", 340, HEAD + 240, 270, 64, tr("Spegni", "Power off"), 5,
                   confirm=tr("Togliere l'alimentazione ai dispositivi?", "Switch off the devices?")),
        cmd_button("b_rst_c", 50, HEAD + 320, 270, 64, tr("Azzera contatori", "Reset counters"), 7, fill=GREY,
                   confirm=tr("Azzerare le accensioni eseguite dal banco e il contatore delle accensioni di tutti i "
                              "dispositivi?",
                              "Reset the power-on cycles of the bench and the power-on counter of all the devices?")),
        cmd_button("b_rst_t", 50 + 290, HEAD + 320, 270, 64, tr("Azzera tempo", "Reset time"), 8, fill=GREY,
                   confirm=tr("Azzerare il contatore del tempo di tutti i dispositivi?",
                              "Reset the time counter of all the devices?")),
        cmd_button("b_test_mb", 50, HEAD + 400, 270, 64, tr("Test Modbus", "Modbus test"), 9),
    ]
    y = HEAD + 490
    o.append(text("h_state", 50, y, 560, 36, tr("Stato", "State"), size=22, color=MUTED))
    o.append(value("v_state", 50, y + 40, 560, 56, "bench.state", "{value}", size=24))
    o.append(led("l_run", 50, y + 110, 36, "bench.running"))
    o.append(text("c_run", 96, y + 110, 200, 36, tr("In corso", "Running")))
    o.append(led("l_pause", 320, y + 110, 36, "bench.paused", on=AMBER))
    o.append(text("c_pause", 366, y + 110, 200, 36, tr("In pausa", "Paused")))
    o.append(led("l_relay", 50, y + 160, 36, "io.out0"))
    o.append(text("c_relay", 96, y + 160, 500, 36, tr("Teleruttore chiuso (uscita 0)", "Contactor closed (output 0)")))
    rows = [
        ("v_cycles", "bench.cycle_count", tr("Accensioni eseguite: {value:.0f}", "Power-on cycles: {value:.0f}")),
        ("v_anom", "bench.anomaly_count", tr("Accensioni con anomalia: {value:.0f}",
                                             "Cycles with an anomaly: {value:.0f}")),
        ("v_elapsed", "bench.elapsed_s", tr("Tempo dall'avvio: {value:hms}", "Time from the start: {value:hms}")),
        ("v_next", "bench.next_state_s", tr("Alla fase successiva: {value:hms}", "To the next phase: {value:hms}")),
        ("v_online", "bench.online_count", tr("In linea: {value:.0f}", "Online: {value:.0f}")),
        ("v_enabled", "bench.enabled_count", tr("Abilitati: {value:.0f}", "Enabled: {value:.0f}")),
    ]
    for k, (id_, t_, f) in enumerate(rows):
        o.append(value(id_, 50, y + 215 + k * 44, 560, 40, t_, f, size=22))
    # Right: the devices.
    x0 = 660
    o.append(rect("bg_dut", x0, HEAD + 20, 1230, 960))
    cols = [(0, 70, tr("N.", "No.")), (70, 230, tr("Indirizzo", "Address")), (300, 60, tr("Abil.", "On")),
            (360, 60, "HTTP"), (420, 230, tr("Stato", "State")), (770, 110, tr("Avvio", "Boot")),
            (880, 110, tr("Contatore", "Counter")), (990, 220, tr("Errore SSH", "SSH error"))]
    for k, (cx, cw, lab) in enumerate(cols):
        o.append(text(f"hd_{k}", x0 + 20 + cx, HEAD + 30, cw, 36, lab, size=18, color=MUTED))
    row_h = 54.0
    for i in range(N_DUT):
        d = dut(i)
        ry = HEAD + 76 + i * row_h
        o.append(text(f"n_{d}", x0 + 20, ry, 70, row_h - 6, f"{i + 1:02d}", size=20, color=MUTED))
        o.append(value(f"ip_{d}", x0 + 90, ry, 230, row_h - 6, f"{d}_cfg.ip", "{value}", size=20))
        o.append(led(f"en_{d}", x0 + 330, ry + 9, 30, f"{d}_cfg.enabled", on=BLUE))
        o.append(led(f"on_{d}", x0 + 390, ry + 9, 30, f"{d}.online"))
        o.append(dut_state_lamp(f"st_{d}", x0 + 440, ry + 4, 190, row_h - 14, f"{d}.state"))
        # The value read, next to the state (counter read and expected, or after a test or a reset).
        o.append(value(f"nt_{d}", x0 + 630, ry, 150, row_h - 6, f"{d}.note", "{value}", size=15))
        o.append(value(f"bt_{d}", x0 + 790, ry, 110, row_h - 6, f"{d}.boot_s", "{value:.1f} s", size=20))
        o.append(value(f"ct_{d}", x0 + 900, ry, 110, row_h - 6, f"{d}.counter", "{value:.0f}", size=20))
        o.append(value(f"se_{d}", x0 + 1010, ry, 220, row_h - 6, f"{d}.ssh_error", "{value}", size=14,
                       color=MUTED))
    # The outcome of the last manual command, under the table.
    o.append(value("v_cmd_result", x0 + 20, HEAD + 76 + N_DUT * row_h - 2, 1190, 38, "bench.cmd_result", "{value}",
                   size=18))
    return page("bench", "Banco", "Bench", o)


def page_devices() -> dict:
    o = [text("i_dev", 40, HEAD + 10, 1840, 50,
              tr("Indirizzo IP di ogni dispositivo in prova. «Nel test» lo include nei cicli; «Modbus» controlla il "
                 "suo contatore delle accensioni. L'URL interrogato nasce dal modello in Impostazioni.",
                 "IP address of each device under test. «In the test» includes it in the cycles; «Modbus» checks "
                 "its power-on counter. The URL asked comes from the template in Settings."),
              size=18, color=MUTED, text_wrap=True)]
    row_h = 54.0
    for half in range(2):
        x0 = 40 + half * 940
        o.append(text(f"dh_ip_{half}", x0 + 80, HEAD + 70, 260, 36, tr("Indirizzo IP", "IP address"),
                      color=MUTED))
        o.append(text(f"dh_url_{half}", x0 + 640, HEAD + 70, 260, 36, "URL", color=MUTED))
        for k in range(N_DUT // 2):
            i = half * (N_DUT // 2) + k
            d = dut(i)
            ry = HEAD + 116 + k * (row_h + 46)
            o.append(text(f"dn_{d}", x0, ry, 70, row_h, f"{i + 1:02d}", size=22, color=MUTED))
            o.append(text_field(f"dip_{d}", x0 + 80, ry - 8, 260, 70, f"{d}_cfg.ip"))
            o.append(checkbox(f"den_{d}", x0 + 360, ry + 8, 150, 40, tr("Nel test", "In the test"),
                              f"{d}_cfg.enabled"))
            o.append(checkbox(f"dmb_{d}", x0 + 510, ry + 8, 120, 40, "Modbus", f"{d}_cfg.modbus"))
            o.append(value(f"durl_{d}", x0 + 640, ry, 260, row_h, f"{d}.url", "{value}", size=14,
                           color=MUTED))
            o.append(value(f"dhs_{d}", x0 + 80, ry + 64, 820, 30, f"{d}.http_status",
                           tr("HTTP {value:.0f}", "HTTP {value:.0f}"), size=14, color=MUTED))
    return page("devices", "Dispositivi", "Devices", o)


def page_settings() -> dict:
    o = [rect("bg_set", 30, HEAD + 20, 900, 960),
         text("h_time", 50, HEAD + 30, 860, 40, tr("Tempi", "Times"), size=22, color=MUTED)]
    sps = [
        ("sp_pre", tr("Attesa dopo l'accensione (s)", "Wait after power-on (s)"), "bench.pre_check_s", 0, 3600, 5),
        ("sp_off", tr("Attesa a spento (s)", "Wait with the power off (s)"), "bench.poweroff_s", 0, 3600, 5),
        ("sp_max", tr("Tempo massimo per rispondere tutti (s)", "Time limit for all to answer (s)"),
         "bench.max_startup_s", 1, 3600, 5),
        ("sp_step", tr("Attesa fra le fasi (s)", "Wait between phases (s)"), "bench.step_s", 0, 600, 1),
        ("sp_start", tr("Conteggio di partenza", "Start count"), "bench.cycle_start", 0, 65535, 1),
    ]
    for k, (id_, lab, t_, lo, hi, st) in enumerate(sps):
        o.append(setpoint(id_, 50, HEAD + 90 + k * 90, 860, 70, lab, t_, lo, hi, st))
    o.append(text("i_start", 50, HEAD + 540, 860, 60,
                  tr("Lo stop e un guasto copiano qui le accensioni eseguite: il test successivo riparte da lì.",
                     "A stop and a failure copy the cycles done here: the next test goes on from there."),
                  size=16, color=MUTED, text_wrap=True))
    o += [rect("bg_opt", 960, HEAD + 20, 930, 960),
          text("h_opt", 980, HEAD + 30, 880, 40, tr("Opzioni", "Options"), size=22, color=MUTED),
          checkbox("cb_ssh", 980, HEAD + 90, 880, 44,
                   tr("Riavvio via SSH invece di togliere l'alimentazione", "Restart over SSH instead of power off"),
                   "bench.use_ssh"),
          checkbox("cb_mb", 980, HEAD + 150, 880, 44,
                   tr("Controllo Modbus del contatore delle accensioni", "Modbus check of the power-on counter"),
                   "bench.modbus_check"),
          checkbox("cb_stop", 980, HEAD + 210, 880, 44,
                   tr("Fermati alla prima anomalia (altrimenti contala e continua)",
                      "Stop at the first anomaly (else count it and go on)"),
                   "bench.stop_on_anomaly"),
          text("h_url", 980, HEAD + 290, 880, 36, tr("Modello dell'URL ({ip} = indirizzo)",
                                                     "URL template ({ip} = address)"), color=MUTED),
          text_field("tf_url", 980, HEAD + 330, 880, 76, "bench.url_template"),
          text("i_ssh", 980, HEAD + 420, 880, 160,
               tr("Utente, comando e password dell'SSH stanno nella sorgente «ssh» del progetto (IDE → "
                  "Configurazione → Protocolli). La password va scritta lì: non viaggia nello ZIP.",
                  "User, command and password of SSH are in the source «ssh» of the project (IDE → "
                  "Configuration → Protocols). Write the password there: it does not travel in the ZIP."),
               size=16, color=MUTED, text_wrap=True, text_valign="top")]
    return page("settings", "Impostazioni", "Settings", o)


def page_report() -> dict:
    o = [text("h_rep", 40, HEAD + 10, 900, 40,
              tr("Report: ciclo; primo; ultimo; ritardo s; avvio max s; mancanti",
                 "Report: cycle; first; last; delay s; max boot s; missing"), size=18, color=MUTED),
         {"id": oid("dl_report"), "type": "data_log", "x": 40, "y": HEAD + 60, "width": 900, "height": 900,
          "tag": "bench.last_report", "datalog_page_size": 30.0, "bg_color": BG, "font_size": 14,
          "label_font_size": 14, "window_s": 7 * 86400},
         text("h_log", 980, HEAD + 10, 900, 40, tr("Registro", "Log"), size=18, color=MUTED),
         {"id": oid("dl_log"), "type": "data_log", "x": 980, "y": HEAD + 60, "width": 900, "height": 900,
          "tag": "bench.log", "datalog_page_size": 30.0, "bg_color": BG, "font_size": 14,
          "label_font_size": 14, "window_s": 86400}]
    return page("report", "Report", "Report", o)


def build_frame() -> dict:
    return {
        "id": "cornice",
        "nome": "Cornice",
        "larghezza": W,
        "altezza": H,
        "testata": {"altezza": HEAD, "sfondo": PANEL},
        "piede": {"altezza": 0.0},
        "oggetti": [
            {"id": "titolo", "type": "text", "x": 30.0, "y": 0.0, "width": 510.0, "height": HEAD,
             "text_wrap": True, "text_valign": "middle",
             "text": tr("Banco cicli di alimentazione", "Power-cycle bench"),
             "font_size": 28.0, "text_anchor": "start", "color": TEXT},
            {"id": "data_ora", "type": "clock", "x": 550.0, "y": 12.0, "width": 290.0, "height": 52.0,
             "font_size": 24.0, "text_anchor": "end", "color": TEXT, "clock_formato": "data_ora"},
            # The viewer chrome is hidden: these two buttons are the only way to
            # log in from a browser on the network (web engine only).
            {"id": "b_login", "type": "button", "x": 856.0, "y": 12.0, "width": 104.0, "height": 52.0,
             "fill": "#334155", "font_size": 18.0, "color": TEXT, "corner_radius": 10.0,
             "label": "Login", "button_action": {"type": "login"}},
            {"id": "b_logout", "type": "button", "x": 966.0, "y": 12.0, "width": 104.0, "height": 52.0,
             "fill": "#334155", "font_size": 18.0, "color": TEXT, "corner_radius": 10.0,
             "label": "Logout", "button_action": {"type": "logout"}},
            {"id": "nav", "type": "page_navigator", "x": 1080.0, "y": 12.0, "width": 820.0, "height": 52.0,
             "nav_orientation": "horizontal", "nav_fill": True, "nav_gap": 6.0, "nav_source": "roots",
             "corner_radius": 10.0, "font_size": 20.0},
        ],
    }


# ── Assembly ─────────────────────────────────────────────────────────────────

def main() -> None:
    import sys

    out = OUT
    local = "--local" in sys.argv
    if local:
        # Variant for a test on a PC (README, «Prova sul PC»): no I/O module (the
        # script writes io.out0 as a plain tag) and Modbus on port 1502.
        out = pathlib.Path(sys.argv[sys.argv.index("--local") + 1]).resolve()
    pages = [page_bench(), page_devices(), page_settings(), page_report()]
    frame = build_frame()
    project = {
        "meta": {
            "name": "PowerCycleBench",
            "version": "0.1.0",
            "description": "Power-cycle test bench on a PLX800: output 0 drives the contactor of up to 16 "
                           "devices under test (port of PowerSupplyCycleTool).",
        },
        "target": {"kind": "web"},
        "sources": [s for s in build_sources() if not (local and s["kind"] == "plx800_io")],
        "functions": [],
        "global_scripts": [build_script()],
        "types": build_types(),
        "tags": build_tags(),
        "page_layout": {
            "size_mode": "fixed",
            "home_page_id": "bench",
            "hide_viewer_chrome": True,
            "default_width": W,
            "default_height": H,
            "page_tree": [{"id": p["id"]} for p in pages],
            "cornice_predefinita": "cornice",
        },
        "languages": {"default": "it", "langs": ["it", "en"], "entries": _entries},
    }
    if local:
        project["meta"]["name"] = "pcb-local"
        for s in project["sources"]:
            if s["kind"] == "modbus_tcp":
                s["port"] = 1502
    # Only the generated files go: the history and the saved values of the
    # persistent tags of a test project survive a rebuild.
    for sub in ("synoptics", "cornici"):
        if (out / sub).exists():
            shutil.rmtree(out / sub)
    (out / "synoptics").mkdir(parents=True)
    (out / "cornici").mkdir()
    header = "# Generated by docs/progetti/power-cycle-bench/build.py: change the generator, not this file.\n"

    def dump(path: pathlib.Path, data) -> None:
        path.write_text(header + yaml.safe_dump(data, sort_keys=False, allow_unicode=True, width=120),
                        encoding="utf-8")

    dump(out / "project.yaml", project)
    dump(out / "cornici" / "cornice.yaml", frame)
    for k, p in enumerate(pages):
        dump(out / "synoptics" / f"{k + 1} {p['id']}.yaml", p)
    if "--zip" in sys.argv:
        # The ZIP for «New project → From ZIP» in the IDE. No secrets.yaml:
        # the SSH password is written in the IDE after the import.
        import json
        import zipfile

        zpath = pathlib.Path(sys.argv[sys.argv.index("--zip") + 1]).resolve()
        with zipfile.ZipFile(zpath, "w", zipfile.ZIP_DEFLATED) as z:
            z.writestr("manifest.json", json.dumps({"name": project["meta"]["name"]}))
            for f in sorted(out.rglob("*.yaml")):
                rel = f.relative_to(out)
                if rel.parts[0] in ("synoptics", "cornici") or str(rel) == "project.yaml":
                    z.write(f, str(rel))
        print(f"written {zpath}")
    print(f"written {out} ({len(project['tags'])} tags, {len(project['sources'])} sources, {len(pages)} pages)")


if __name__ == "__main__":
    main()
