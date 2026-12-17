// DraveForms 1.0 - PDF-formulieren invullen, ook die voor Adobe (Dravenlock, Roger & Claudio).
// Rust + WebView2 + pdf.js (Mozilla, Apache-2.0). Het scherm staat in src/forms.html;
// dit bestand opent en bewaart de PDF en houdt de instellingen bij.
#![windows_subsystem = "windows"]

mod assets;

use std::borrow::Cow;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use base64::Engine;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageLevel};
use serde_json::{json, Map, Value};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::IconExtWindows;
use tao::window::{Icon, Window, WindowBuilder};
use wry::{WebContext, WebView, WebViewBuilder};

const APP: &str = "DraveForms";
const VERSIE: &str = env!("CARGO_PKG_VERSION");
const PAGINA: &str = include_str!("forms.html");
const LOGO: &[u8] = include_bytes!("../assets/icon128.png");

fn app_map() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| PathBuf::from("."))
}
fn cfg_pad() -> PathBuf {
    app_map().join("draveforms_config.json")
}
fn log_fout(s: &str) {
    let p = app_map().join("cache");
    let _ = std::fs::create_dir_all(&p);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(p.join("error.log")) {
        let _ = writeln!(f, "{}", s);
    }
}
fn lees_cfg() -> Map<String, Value> {
    std::fs::read_to_string(cfg_pad()).ok()
        .and_then(|s| serde_json::from_str::<Value>(s.trim_start_matches('\u{feff}')).ok())
        .and_then(|v| v.as_object().cloned()).unwrap_or_default()
}
fn bewaar_cfg(c: &Map<String, Value>) {
    if let Ok(s) = serde_json::to_string_pretty(&Value::Object(c.clone())) {
        let _ = std::fs::write(cfg_pad(), s);
    }
}
fn t<'a>(en: bool, nl: &'a str, eng: &'a str) -> &'a str {
    if en { eng } else { nl }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(h: isize, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> isize;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultLocaleName(buf: *mut u16, len: i32) -> i32;
}
fn open_extern(url: &str) {
    if url.starts_with("https://") || url.starts_with("http://") || url.starts_with("mailto:") {
        let (op, f) = (wide("open"), wide(url));
        unsafe { ShellExecuteW(0, op.as_ptr(), f.as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
    }
}
fn systeem_nl() -> bool {
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), 85) };
    n > 1 && String::from_utf16_lossy(&buf[..(n as usize - 1)]).to_lowercase().starts_with("nl")
}
fn js(wv: &WebView, code: &str) {
    if let Err(e) = wv.evaluate_script(code) {
        log_fout(&format!("js: {e}"));
    }
}
fn melding(win: &Window, tekst: &str) {
    let _ = MessageDialog::new().set_parent(win).set_level(MessageLevel::Error).set_title(APP).set_description(tekst).set_buttons(MessageButtons::Ok).show();
}
fn mime(pad: &str) -> &'static str {
    match pad.rsplit('.').next().unwrap_or("") {
        "mjs" | "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "gif" => "image/gif",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// Gedeeld met de webview-protocolhandler: de open PDF en de net bewaarde bytes.
#[derive(Default)]
struct Gedeeld {
    doc: Vec<u8>,
    klaar: Option<Vec<u8>>,
}
struct Staat {
    cfg: Map<String, Value>,
    en: bool,
    pad: Option<PathBuf>,
    gedeeld: Arc<Mutex<Gedeeld>>,
}
fn naam_van(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}
fn laad(win: &Window, wv: &WebView, st: &mut Staat, p: PathBuf) {
    match std::fs::read(&p) {
        Ok(b) => {
            if let Ok(mut g) = st.gedeeld.lock() {
                g.doc = b;
            }
            let naam = naam_van(&p);
            win.set_title(&format!("{APP} \u{2014} {naam}"));
            if let Some(d) = p.parent() {
                st.cfg.insert("map".into(), json!(d.to_string_lossy()));
                bewaar_cfg(&st.cfg);
            }
            st.pad = Some(p);
            js(wv, &format!("DF.laad({})", Value::String(naam)));
        }
        Err(e) => melding(win, &format!("{}\n\n{e}", t(st.en, "Deze PDF kan niet worden geopend.", "This PDF cannot be opened."))),
    }
}
fn schrijf(p: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = p.with_extension("dfsave.tmp");
    std::fs::write(&tmp, data)?;
    if let Err(e) = std::fs::rename(&tmp, p) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

fn verwerk(win: &Window, wv: &WebView, st: &mut Staat, ruw: &str, cf: &mut ControlFlow) {
    let v: Value = match serde_json::from_str(ruw) {
        Ok(v) => v,
        Err(_) => return,
    };
    let en = st.en;
    match v.get("cmd").and_then(|x| x.as_str()).unwrap_or("") {
        "ready" => {
            // geopend via "Openen met" of slepen op het icoon
            if let Some(a) = std::env::args().nth(1) {
                let p = PathBuf::from(a);
                if p.is_file() && st.pad.is_none() {
                    laad(win, wv, st, p);
                }
            }
        }
        "open" => {
            let mut d = FileDialog::new().set_parent(win).set_title(t(en, "PDF openen", "Open PDF")).add_filter("PDF", &["pdf"]);
            if let Some(m) = st.cfg.get("map").and_then(|x| x.as_str()) {
                if Path::new(m).is_dir() {
                    d = d.set_directory(m);
                }
            }
            if let Some(p) = d.pick_file() {
                laad(win, wv, st, p);
            }
        }
        "save" => {
            let data = st.gedeeld.lock().ok().and_then(|mut g| g.klaar.take());
            let Some(data) = data else {
                js(wv, "DF.saveFailed()");
                return;
            };
            let als = v.get("as").and_then(|x| x.as_bool()).unwrap_or(false);
            let doel = if als || st.pad.is_none() {
                let mut d = FileDialog::new().set_parent(win).set_title(t(en, "PDF opslaan als", "Save PDF as")).add_filter("PDF", &["pdf"]);
                // de laatst gekozen opslagmap (bijvoorbeeld het bureaublad) staat weer klaar
                let vorige = st.cfg.get("savemap").and_then(|x| x.as_str()).map(PathBuf::from).filter(|m| m.is_dir());
                if let Some(m) = vorige {
                    d = d.set_directory(m);
                } else if let Some(m) = st.pad.as_ref().and_then(|p| p.parent()) {
                    d = d.set_directory(m);
                }
                if let Some(p) = &st.pad {
                    let stam = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                    d = d.set_file_name(format!("{stam} {}.pdf", t(en, "ingevuld", "filled")));
                }
                match d.save_file() {
                    Some(mut p) => {
                        if !p.extension().map(|e| e.to_string_lossy().eq_ignore_ascii_case("pdf")).unwrap_or(false) {
                            p = PathBuf::from(format!("{}.pdf", p.to_string_lossy()));
                        }
                        p
                    }
                    None => {
                        js(wv, "DF.saveFailed()");
                        return;
                    }
                }
            } else {
                st.pad.clone().unwrap()
            };
            match schrijf(&doel, &data) {
                Ok(_) => {
                    if v.get("quit").and_then(|x| x.as_bool()).unwrap_or(false) {
                        *cf = ControlFlow::Exit;
                        return;
                    }
                    if let Ok(mut g) = st.gedeeld.lock() {
                        g.doc = data;
                    }
                    let naam = naam_van(&doel);
                    let map = doel.parent().map(|m| m.to_string_lossy().to_string()).unwrap_or_default();
                    if als {
                        st.cfg.insert("savemap".into(), json!(map));
                        bewaar_cfg(&st.cfg);
                    }
                    win.set_title(&format!("{APP} \u{2014} {naam}"));
                    st.pad = Some(doel);
                    js(wv, &format!("DF.saved({},{})", Value::String(naam), Value::String(map)));
                }
                Err(e) => {
                    log_fout(&format!("opslaan: {e}"));
                    melding(win, &format!("{}\n\n{e}", t(en,
                        "Opslaan is niet gelukt. Staat het bestand misschien nog open in een ander programma?",
                        "Saving failed. Is the file perhaps still open in another program?")));
                    js(wv, "DF.saveFailed()");
                }
            }
        }
        "cfg" => {
            if let Some(k) = v.get("key").and_then(|x| x.as_str()) {
                st.cfg.insert(k.to_string(), v.get("value").cloned().unwrap_or(Value::Null));
                bewaar_cfg(&st.cfg);
                if k == "lang" {
                    let l = st.cfg.get("lang").and_then(|x| x.as_str()).unwrap_or("");
                    st.en = if l == "en" { true } else if l == "nl" { false } else { !systeem_nl() };
                }
            }
        }
        "zoom" => {
            let f = v.get("f").and_then(|x| x.as_f64()).unwrap_or(1.0).clamp(0.8, 2.2);
            let _ = wv.zoom(f);
            st.cfg.insert("zoom".into(), json!(f));
            bewaar_cfg(&st.cfg);
        }
        "open_url" => open_extern(v.get("url").and_then(|x| x.as_str()).unwrap_or("")),
        "show_file" => {
            // de map openen met het bestand meteen geselecteerd
            if let Some(p) = &st.pad {
                let (op, ex, par) = (wide("open"), wide("explorer.exe"), wide(&format!("/select,\"{}\"", p.to_string_lossy())));
                unsafe { ShellExecuteW(0, op.as_ptr(), ex.as_ptr(), par.as_ptr(), std::ptr::null(), 1) };
            }
        }
        "quit" => *cf = ControlFlow::Exit,
        _ => {}
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| log_fout(&format!("paniek: {info}"))));
    let cfg = lees_cfg();
    let l = cfg.get("lang").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let snl = systeem_nl();
    let en = if l == "en" { true } else if l == "nl" { false } else { !snl };
    let zoom = cfg.get("zoom").and_then(|x| x.as_f64()).unwrap_or(1.0).clamp(0.8, 2.2);
    let mut init = cfg.clone();
    init.insert("version".into(), json!(VERSIE));
    init.insert("sysnl".into(), json!(snl));
    init.insert("logo".into(), json!(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(LOGO))));
    let init = format!("window.__dfCfg = {};", Value::Object(init));

    let ev = EventLoopBuilder::<String>::with_user_event().build();
    let proxy = ev.create_proxy();
    let mut wb = WindowBuilder::new().with_title(APP).with_inner_size(tao::dpi::LogicalSize::new(1280.0, 900.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(700.0, 500.0));
    if let Ok(icon) = Icon::from_resource(1, None) {
        wb = wb.with_window_icon(Some(icon));
    }
    let win = match wb.build(&ev) {
        Ok(w) => w,
        Err(e) => {
            log_fout(&format!("venster: {e}"));
            return;
        }
    };
    let gedeeld = Arc::new(Mutex::new(Gedeeld::default()));
    let g2 = gedeeld.clone();
    let data = app_map().join("cache").join("webview");
    let _ = std::fs::create_dir_all(&data);
    let mut ctx = WebContext::new(Some(data));
    let wv = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_initialization_script(&init)
        .with_custom_protocol("draveforms".into(), move |_id, req| {
            let pad = req.uri().path().to_string();
            let ok = |ct: &str, body: Cow<'static, [u8]>| {
                wry::http::Response::builder().header("Content-Type", ct).header("Cache-Control", "no-store").body(body).unwrap()
            };
            if pad == "/" {
                return ok("text/html; charset=utf-8", Cow::Borrowed(PAGINA.as_bytes()));
            }
            if pad == "/doc" {
                let b = g2.lock().map(|g| g.doc.clone()).unwrap_or_default();
                return ok("application/pdf", Cow::Owned(b));
            }
            if pad == "/save" {
                let body = req.body().clone();
                let goed = body.len() > 8 && body.starts_with(b"%PDF");
                if goed {
                    if let Ok(mut g) = g2.lock() {
                        g.klaar = Some(body);
                    }
                }
                return wry::http::Response::builder().status(if goed { 200 } else { 400 }).body(Cow::Borrowed(&b""[..])).unwrap();
            }
            if let Some((_, b)) = assets::BESTANDEN.iter().find(|(n, _)| *n == pad) {
                return ok(mime(&pad), Cow::Borrowed(*b));
            }
            wry::http::Response::builder().status(404).body(Cow::Borrowed(&b""[..])).unwrap()
        })
        .with_url("http://draveforms.localhost/")
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(req.body().clone());
        })
        .with_navigation_handler(|url| {
            if url.starts_with("http://draveforms.localhost") || url.starts_with("about:") || url.starts_with("blob:") || url.starts_with("data:") {
                true
            } else {
                open_extern(&url);
                false
            }
        })
        .with_new_window_req_handler(|url, _f| {
            open_extern(&url);
            wry::NewWindowResponse::Deny
        })
        .with_devtools(false)
        .build(&win);
    let wv = match wv {
        Ok(w) => w,
        Err(e) => {
            log_fout(&format!("webview: {e}"));
            melding(&win, &format!("{}\n\n{e}", t(en,
                "De browser-motor van Windows (WebView2) kon niet starten. Installeer 'Microsoft Edge WebView2 Runtime' via microsoft.com en probeer opnieuw.",
                "The Windows browser engine (WebView2) could not start. Install 'Microsoft Edge WebView2 Runtime' from microsoft.com and try again.")));
            return;
        }
    };
    let _ = wv.zoom(zoom);
    let mut st = Staat { cfg, en, pad: None, gedeeld };
    ev.run(move |event, _, cf| {
        *cf = ControlFlow::Wait;
        let _ = &ctx;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                js(&wv, "try{DF.vraagSluiten()}catch(_){window.ipc.postMessage('{\"cmd\":\"quit\"}')}");
            }
            Event::UserEvent(s) => verwerk(&win, &wv, &mut st, &s, cf),
            _ => {}
        }
    });
}
