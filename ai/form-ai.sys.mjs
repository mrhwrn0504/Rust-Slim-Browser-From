import { ActorManagerParent } from "resource://gre/modules/ActorManagerParent.sys.mjs";
import { NetUtil } from "resource://gre/modules/NetUtil.sys.mjs";
const ScriptInput = Components.Constructor("@mozilla.org/scriptableinputstream;1", "nsIScriptableInputStream", "init"), enc = new TextEncoder(), getWin = () => Services.wm.getMostRecentWindow("navigator:browser");
export class FormAIParent extends JSWindowActorParent {}
let srv = null, tok = "", metaFile = null, actorAdded = false;
function jsonResp(inp, out, trans, code, obj) { const body = enc.encode(typeof obj === "string" ? obj : JSON.stringify(obj)), head = enc.encode(`HTTP/1.1 ${code}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: ${body.length}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n`), pkt = new Uint8Array(head.length + body.length); pkt.set(head); pkt.set(body, head.length); let s = ""; for (let i = 0; i < pkt.length; i += 4096) s += String.fromCharCode(...pkt.subarray(i, i + 4096)); const closeAll = () => { try { out.close(); } catch {} try { inp.close(); } catch {} try { trans.close(0); } catch {} }; try { const sis = Cc["@mozilla.org/io/string-input-stream;1"].createInstance(Ci.nsIStringInputStream); sis.setByteStringData(s); NetUtil.asyncCopy(sis, out, closeAll); } catch { closeAll(); } }
function setTrayTitle(win, hide) { if (!win) return; Services._formInTray = hide; try { if (hide) { win.minimize(); win._formOrigTitle = win.document.title || "Form"; } win.document.title = hide ? "\u200BFORM_TRAY_HIDE\u200B" : "\u200BFORM_TRAY_SHOW\u200B"; win.setTimeout(() => { try { if (win.document.title.includes("FORM_TRAY_")) win.document.title = win._formOrigTitle || "Form"; } catch {} }, 600); if (hide) Services._formEnterTray?.(win); } catch {} }
async function queryTab(win, data) { const wg = win?.gBrowser?.selectedBrowser?.browsingContext?.currentWindowGlobal; return wg ? wg.getActor("FormAI").sendQuery("FormAI:Exec", data) : { ok: false, error: "no_active_tab" }; }
async function dispatch(method, url, hdrs, bodyText) {
  if (hdrs.origin) return [403, { error: "origin_blocked" }]; if (hdrs.host && !/^(127\.0\.0\.1|localhost)(:\d+)?$/i.test(hdrs.host)) return [403, { error: "bad_host" }];
  const [path, qs = ""] = url.split("?"), win = getWin(), gb = win?.gBrowser;
  if (method === "GET" && path === "/health") return [200, { ok: true, brand: "Form", port: srv?.port || 0, tray: !!Services._formInTray, tabCount: gb?.tabs?.length || 0 }];
  if (hdrs["x-form-token"] !== tok && hdrs.authorization !== `Bearer ${tok}`) return [401, { error: "unauthorized" }];
  if (method === "GET" && path === "/tabs") return [200, { ok: true, tabs: Array.from(gb?.tabs || []).map((t, i) => ({ index: i, active: !!t.selected, discarded: t.hasAttribute("discarded"), title: t.label || "", url: t.linkedBrowser?.currentURI?.spec || "" })) }];
  if (method === "GET" && path === "/tree") { const m = /(?:^|&)som=([01])/.exec(qs); return [200, await queryTab(win, { cmd: "tree", som: m ? m[1] === "1" : undefined })]; }
  if (method === "GET" && path === "/read") return [200, await queryTab(win, { cmd: "read" })];
  if (method === "POST" && path === "/act") {
    const op = JSON.parse(bodyText || "{}");
    if (op.op === "quit") { Services._formRealQuit = true; Services.tm.dispatchToMainThread(() => Services.startup.quit(Ci.nsIAppStartup.eAttemptQuit)); return [200, { ok: true, quitting: true }]; }
    if (op.op === "tray") { setTrayTitle(win, op.mode === "hide"); return [200, { ok: true, tray: op.mode === "hide" }]; }
    if (op.op === "trim") { await Services._formHibernateIdleTabs?.(true); Services._formRunHeapClean?.(); return [200, { ok: true, trimmed: true }]; }
    if (op.op === "open" && gb && op.url) { setTrayTitle(win, false); const u = String(op.url), sp = Services.scriptSecurityManager.getSystemPrincipal(); if (op.newTab) gb.selectedTab = gb.addTrustedTab(u, { triggeringPrincipal: sp }); else gb.loadURI(Services.io.newURI(u), { triggeringPrincipal: sp }); return [200, { ok: true, url: u }]; }
    if (op.op === "switch" && gb?.tabs[op.index]) { setTrayTitle(win, false); gb.selectedTab = gb.tabs[op.index]; return [200, { ok: true, index: op.index }]; }
    if (op.op === "close_tab" && gb?.tabs[op.index] && gb.tabs.length > 1) { gb.removeTab(gb.tabs[op.index]); return [200, { ok: true }]; }
    if (["back", "forward", "reload"].includes(op.op) && gb) { gb.selectedBrowser[op.op === "back" ? "goBack" : op.op === "forward" ? "goForward" : "reload"]?.(); return [200, { ok: true }]; }
    return [200, await queryTab(win, { cmd: "act", ...op })];
  }
  return [404, { error: "not_found" }];
}
export function toggleSoM(br) { try { const wg = br?.browsingContext?.currentWindowGlobal; if (!wg) return; Services._formSomState = !Services._formSomState; wg.getActor("FormAI").sendQuery("FormAI:Exec", { cmd: "tree", som: Services._formSomState }).catch(() => {}); } catch {} }
export function startFormAI() {
  if (srv || !Services.prefs.getBoolPref("form.ai.enabled", true)) return;
  if (!actorAdded) { actorAdded = true; ActorManagerParent.addJSWindowActors({ FormAI: { parent: { esModuleURI: "resource:///modules/form-ai.sys.mjs" }, child: { esModuleURI: "resource:///actors/FormAIChild.sys.mjs" }, allFrames: false, safeForUntrustedWebProcess: true, matches: ["http://*/*", "https://*/*", "about:*", "file://*/*"] } }); }
  const b = new Uint8Array(12); crypto.getRandomValues(b); tok = [...b].map(x => x.toString(16).padStart(2, "0")).join("");
  const s = Cc["@mozilla.org/network/server-socket;1"].createInstance(Ci.nsIServerSocket); try { s.init(Services.prefs.getIntPref("form.ai.port", 19288), true, 16); } catch { s.init(-1, true, 16); } srv = s;
  s.asyncListen({ onSocketAccepted(_sk, trans) { let raw = "", done = false; const inp = trans.openInputStream(0, 8192, 16).QueryInterface(Ci.nsIAsyncInputStream), out = trans.openOutputStream(0, 0, 0), si = new ScriptInput(inp); const rdr = { onInputStreamReady(st) { if (done) return; try { const n = st.available(); if (n > 0) raw += si.read(n); const sp = raw.indexOf("\r\n\r\n"); if (sp >= 0) { const ls = raw.slice(0, sp).split("\r\n"), [m, u] = (ls[0] || "").split(" "), h = {}; for (const l of ls.slice(1)) { const c = l.indexOf(":"); if (c > 0) h[l.slice(0, c).trim().toLowerCase()] = l.slice(c + 1).trim(); } const need = Number(h["content-length"] || 0), br = raw.slice(sp + 4); if (br.length >= need) { done = true; const bb = new Uint8Array(need); for (let i = 0; i < need; i++) bb[i] = br.charCodeAt(i) & 255; dispatch(m, u || "/", h, new TextDecoder().decode(bb)).then(([c, r]) => jsonResp(inp, out, trans, c === 200 ? "200 OK" : c === 401 ? "401 Unauthorized" : c === 403 ? "403 Forbidden" : "404 Not Found", r), e => jsonResp(inp, out, trans, "500 Error", { error: String(e) })); return; } } st.asyncWait(rdr, 0, 0, Services.tm.mainThread); } catch (e) { done = true; jsonResp(inp, out, trans, "400 Bad Request", { error: String(e) }); } } }; inp.asyncWait(rdr, 0, 0, Services.tm.mainThread); }, onStopListening() {} });
  try { metaFile = Services.dirsvc.get("ProfD", Ci.nsIFile); metaFile.append("form-ai.json"); IOUtils.writeUTF8(metaFile.path, JSON.stringify({ port: s.port, token: tok, pid: Services.appinfo.processID, endpoints: ["/health", "/tabs", "/tree", "/read", "/act"] })).catch(() => {}); } catch {}
  Services.obs.addObserver({ observe() { try { srv?.close(); srv = null; } catch {} try { if (metaFile?.exists()) metaFile.remove(false); } catch {} } }, "quit-application-granted");
}