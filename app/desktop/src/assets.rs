//! Entrega as telas embutidas para a webview.

use std::borrow::Cow;

use wry::http::Response;

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

pub fn serve(path: &str) -> Response<Cow<'static, [u8]>> {
    let wanted = path.trim_start_matches('/');
    let (name, body) = ASSETS
        .iter()
        .find(|(n, _)| *n == wanted)
        .or_else(|| ASSETS.iter().find(|(n, _)| *n == "index.html"))
        .copied()
        .unwrap_or(("index.html", b"rode npm run build em app/"));
    Response::builder()
        .header("Content-Type", mime(name))
        .body(Cow::Borrowed(body))
        .expect("cabeçalho fixo")
}

fn mime(name: &str) -> &'static str {
    match name.rsplit('.').next() {
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("html") => "text/html; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("json") => "application/json",
        _ => "application/octet-stream",
    }
}
