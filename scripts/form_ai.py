import json, pathlib, subprocess, sys, time, urllib.request
META = pathlib.Path(r"C:\Users\Administrator\AppData\Local\Browser\profile\form-ai.json")
EXE = r"C:\Users\Administrator\AppData\Local\Browser\AetherBrowser.exe"
def call(ep, body=None):
    if not META.exists():
        subprocess.Popen([EXE]); t0 = time.time()
        while time.time() - t0 < 8 and not META.exists(): time.sleep(0.15)
    m = json.loads(META.read_text(encoding="utf-8")); is_post = ep == "act"
    req = urllib.request.Request(f"http://127.0.0.1:{m['port']}/{ep}", data=(json.dumps(body) if isinstance(body, dict) else body or "{}").encode("utf-8") if is_post else None, method="POST" if is_post else "GET", headers={"X-Form-Token": m["token"], "Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=20) as r: return r.read().decode("utf-8")
if len(sys.argv) > 1 and sys.argv[1] == "mcp":
    TOOLS = [{"name": n, "description": d, "inputSchema": {"type": "object", "properties": s}} for n, d, s in [("form_tabs", "List tabs & discarded states", {}), ("form_tree", "DOM + iframe + SoM px/py coords", {"som": {"type": "boolean"}}), ("form_read", "Clean Markdown", {"max": {"type": "integer"}}), ("form_mem", "Live RAM breakdown", {"full": {"type": "boolean"}}), ("form_net", "Recent JSON/4xx+ XHR events", {}), ("form_act", "Batch/open/wait/click/type/key/tray/trim/quit", {"op": {"type": "string"}, "url": {"type": "string"}, "id": {"type": "integer"}, "selector": {"type": "string"}, "text": {"type": "string"}, "steps": {"type": "array"}, "silent": {"type": "boolean"}, "wake": {"type": "boolean"}, "force": {"type": "boolean"}, "mode": {"type": "string"}})]]
    for line in sys.stdin:
        if not line.strip(): continue
        msg = json.loads(line); mid, meth, prm = msg.get("id"), msg.get("method"), msg.get("params") or {}
        out = {"protocolVersion": "2024-11-05", "capabilities": {"tools": {}}, "serverInfo": {"name": "form-browser-ai", "version": "2.1"}} if meth == "initialize" else {"tools": TOOLS} if meth == "tools/list" else {"content": [{"type": "text", "text": call(f"tree?som={'1' if (prm.get('arguments') or {}).get('som') else '0'}" if prm.get("name") == "form_tree" else f"read?max={(prm.get('arguments') or {}).get('max', 16000)}" if prm.get("name") == "form_read" else f"mem?full={'1' if (prm.get('arguments') or {}).get('full') else '0'}" if prm.get("name") == "form_mem" else "net" if prm.get("name") == "form_net" else "act" if prm.get("name") == "form_act" else "tabs", (prm.get("arguments") or {}) if prm.get("name") == "form_act" else None)}]} if meth == "tools/call" else None
        if mid is not None and out is not None: sys.stdout.write(json.dumps({"jsonrpc": "2.0", "id": mid, "result": out}, ensure_ascii=False) + "\n"); sys.stdout.flush()
else: print(call(sys.argv[1] if len(sys.argv) > 1 else "health", sys.argv[2] if len(sys.argv) > 2 else None))