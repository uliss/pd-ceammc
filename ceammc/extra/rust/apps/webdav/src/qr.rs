use local_ip_address::local_ip;
use quirt::{ErrorCorrection, Renderer, Style};

pub fn generate_code(port: u16) -> Result<String, String> {
    let ip = local_ip().unwrap_or_else(|_| "127.0.0.1".parse().unwrap());
    let url = format!("http://{}:{}", ip, port);

    let code = Renderer::new()
        .style(Style::Ansi)
        .error_correction(ErrorCorrection::Low)
        .render(&url)
        .map_err(|e| e.to_string())?
        .to_string();

    Ok(code)
}
