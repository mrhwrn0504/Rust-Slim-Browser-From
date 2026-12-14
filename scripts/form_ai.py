import json, pathlib, sys, urllib.request
m = json.loads(pathlib.Path(r"C:\Users\Administrator\AppData\Local\Browser\profile\form-ai.json").read_text(encoding="utf-8"))
cmd, arg = (sys.argv[1] if len(sys.argv) > 1 else "health"), (sys.argv[2] if len(sys.argv) > 2 else None)
req = urllib.request.Request(f"http://127.0.0.1:{m['port']}/{'act' if cmd == 'act' else cmd}", data=(arg or "{}").encode("utf-8") if cmd == "act" else None, method="POST" if cmd == "act" else "GET", headers={"X-Form-Token": m["token"], "Content-Type": "application/json"})
with urllib.request.urlopen(req, timeout=10) as r: print(r.read().decode("utf-8"))
