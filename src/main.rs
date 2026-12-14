//! Noctorium GTK: the full Noctorium player in a GTK 4 window, on Noctorium's Kotlin engine.
//!
//! A GTK window with a header bar and a WebKitGTK view. The view shows a loading page while the engine starts, then
//! the player's page the engine serves. Links out go to the browser; closing the window stops the engine; a second
//! launch brings the first window forward, as a GTK application does.

mod engine;

use engine::Engine;
use gtk::prelude::*;
use gtk::{gio, glib};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;
use webkit::prelude::*;

const APP_ID: &str = "app.noctorium.gtk";
const LOADING: &str = include_str!("loading.html");
const MARK: &[u8] = include_bytes!("../data/app.noctorium.gtk.png");
const CLASSIC_MARK: &[u8] = include_bytes!("../data/app.noctorium.gtk-classic.png");

/// The App icon setting's picture as the window's icon. GTK 4 names a window's icon from the icon theme, so the classic
/// picture is written once to a folder of its own that the theme is told to look in.
fn set_icon(window: &gtk::Window, style: &str) {
    if style != "CLASSIC" {
        window.set_icon_name(Some(APP_ID));
        return;
    }
    let folder = glib::user_data_dir().join("noctorium-gtk");
    let file = folder.join(format!("{APP_ID}-classic.png"));
    if !file.exists() && (std::fs::create_dir_all(&folder).is_err() || std::fs::write(&file, CLASSIC_MARK).is_err()) {
        return;
    }
    gtk::IconTheme::for_display(&gtk::prelude::WidgetExt::display(window)).add_search_path(&folder);
    window.set_icon_name(Some(&format!("{APP_ID}-classic")));
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id(APP_ID).build();
    let running: Rc<RefCell<Option<Engine>>> = Rc::default();
    let shared = running.clone();
    app.connect_activate(move |app| activate(app, &shared));
    // Ended by the session or Ctrl+C, it closes as if its window were closed, so the engine stops with it.
    #[cfg(unix)]
    for signal in [libc_sigterm(), libc_sigint()] {
        let app = app.clone();
        glib::unix_signal_add_local(signal, move || {
            app.quit();
            glib::ControlFlow::Break
        });
    }
    let code = app.run();
    if let Some(engine) = running.borrow_mut().take() {
        engine.stop(Duration::from_secs(5));
    }
    code
}

/// The loading page, with the mark inlined, saying [words]; [problem] turns it into the page that offers a retry.
fn loading_page(words: Option<&str>) -> String {
    let page = LOADING.replace("src=\"noctorium.png\"", &format!("src=\"data:image/png;base64,{}\"", base64(MARK)));
    match words {
        None => page,
        Some(words) => page.replace("</body>", &format!("<script>window.problem({})</script></body>", js_string(words))),
    }
}

fn activate(app: &gtk::Application, running: &Rc<RefCell<Option<Engine>>>) {
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }
    let view = webkit::WebView::new();
    if let Some(settings) = webkit::prelude::WebViewExt::settings(&view) {
        // The player plays its music in the page, and must go on doing so in the background.
        settings.set_media_playback_requires_user_gesture(false);
        settings.set_enable_developer_extras(cfg!(debug_assertions));
    }
    view.set_background_color(&gtk::gdk::RGBA::new(0.0, 0.0, 0.0, 1.0));
    // Gives the page a way to change the window's icon: an address the policy below answers and never opens. (Not
    // __noctoriumShell, which offers a mini player this window does not have.)
    if let Some(content) = view.user_content_manager() {
        content.add_script(&webkit::UserScript::new(
            "window.noctoriumShell = { setIcon: (style) => { location.href = 'noctorium:icon/' + encodeURIComponent(style); } };",
            webkit::UserContentInjectedFrames::TopFrame,
            webkit::UserScriptInjectionTime::Start,
            &[],
            &[],
        ));
    }

    let header = gtk::HeaderBar::new();
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Noctorium")
        .default_width(1280)
        .default_height(820)
        .icon_name(APP_ID)
        .child(&view)
        .build();
    window.set_titlebar(Some(&header));
    window.set_size_request(720, 520);

    // The engine's page stays in the window; every other page opens in the browser, and the loading page's retry
    // starts the engine again.
    let retry_running = running.clone();
    view.connect_decide_policy(move |view, decision, kind| {
        let Some(navigation) = decision.downcast_ref::<webkit::NavigationPolicyDecision>() else { return false };
        let Some(uri) = navigation.navigation_action().and_then(|mut a| a.request()).and_then(|r| r.uri()) else { return false };
        let uri = uri.to_string();
        if let Some(style) = uri.strip_prefix("noctorium:icon/") {
            decision.ignore();
            if let Some(window) = view.root().and_downcast::<gtk::Window>() {
                set_icon(&window, style);
            }
            return true;
        }
        if uri == "noctorium:retry" {
            decision.ignore();
            if let Some(engine) = retry_running.borrow_mut().take() {
                engine.stop(Duration::from_secs(5));
            }
            view.load_html(&loading_page(None), None);
            start(view.clone(), retry_running.clone());
            return true;
        }
        let ours = uri.starts_with("http://127.0.0.1:") || uri.starts_with("about:") || uri.starts_with("data:");
        if kind == webkit::PolicyDecisionType::NewWindowAction || !ours {
            decision.ignore();
            if uri.starts_with("http://") || uri.starts_with("https://") {
                let _ = gio::AppInfo::launch_default_for_uri(&uri, None::<&gio::AppLaunchContext>);
            }
            return true;
        }
        false
    });
    // The page's title, as the window's.
    view.connect_title_notify(|view| {
        if let Some(window) = view.root().and_downcast::<gtk::Window>() {
            let title = view.title().map(|t| t.to_string()).filter(|t| !t.is_empty()).unwrap_or_else(|| "Noctorium".into());
            window.set_title(Some(&title));
        }
    });

    view.load_html(&loading_page(None), None);
    window.present();
    start(view, running.clone());
}

/// Starts the engine on a thread of its own, and shows its page, or why not, back on the window's thread.
fn start(view: webkit::WebView, running: Rc<RefCell<Option<Engine>>>) {
    let (tell, told) = mpsc::channel::<Result<Engine, String>>();
    std::thread::spawn(move || {
        let resources = packaged();
        let launcher = engine::find(resources.as_deref(), std::env::var_os("NOCTORIUM_CLI").map(Into::into));
        // The mpv and yt-dlp packaged with the app, so nobody installs either by hand.
        let tools = resources.map(|folder| folder.join("tools")).filter(|tools| tools.join("bin").is_dir());
        let _ = tell.send(Engine::start(&launcher, tools.as_deref(), Duration::from_secs(180)));
    });
    glib::timeout_add_local(Duration::from_millis(100), move || match told.try_recv() {
        Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(mpsc::TryRecvError::Disconnected) => glib::ControlFlow::Break,
        Ok(Ok(engine)) => {
            view.load_uri(&engine.address);
            *running.borrow_mut() = Some(engine);
            watch(view.clone(), running.clone());
            glib::ControlFlow::Break
        }
        Ok(Err(why)) => {
            view.load_html(&loading_page(Some(&why)), None);
            glib::ControlFlow::Break
        }
    });
}

/// Says so if the engine stops by itself.
fn watch(view: webkit::WebView, running: Rc<RefCell<Option<Engine>>>) {
    glib::timeout_add_local(Duration::from_secs(2), move || {
        let mut slot = running.borrow_mut();
        let Some(engine) = slot.as_mut() else { return glib::ControlFlow::Break };
        if engine.stopped() {
            slot.take();
            view.load_html(&loading_page(Some("Noctorium's engine stopped.")), None);
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });
}

/// Where a packaged engine is: beside the program in a folder install (`engine/`), or under /usr/lib/noctorium-gtk
/// and the Flatpak's /app/lib/noctorium-gtk.
fn packaged() -> Option<std::path::PathBuf> {
    let beside = std::env::current_exe().ok()?.parent()?.to_path_buf();
    [beside.clone(), beside.join("../lib/noctorium-gtk"), "/usr/lib/noctorium-gtk".into(), "/app/lib/noctorium-gtk".into()]
        .into_iter()
        .find(|folder| folder.join("engine").exists() || folder.join("tools").exists())
}

#[cfg(unix)]
const fn libc_sigterm() -> i32 {
    15
}

#[cfg(unix)]
const fn libc_sigint() -> i32 {
    2
}

/// A JavaScript string literal for [text].
fn js_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '<' => out.push_str("\\u003c"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Standard base64, for the one picture the loading page shows; no crate for a few lines.
fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
        for i in 0..4 {
            out.push(if i <= chunk.len() { TABLE[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_reads_as_the_standard_says() {
        assert_eq!(base64(b"hello"), "aGVsbG8=");
        assert_eq!(base64(b"hi"), "aGk=");
        assert_eq!(base64(b"abc"), "YWJj");
    }

    #[test]
    fn a_problem_is_said_safely_on_the_loading_page() {
        let page = loading_page(Some("no \"engine\"\n</script>"));
        assert!(page.contains(r#"window.problem("no \"engine\"\n\u003c/script>")"#), "{page}");
        assert!(page.contains("data:image/png;base64,iVBOR"));
    }
}
