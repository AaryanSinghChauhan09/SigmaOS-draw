#![forbid(unsafe_code)]

use sigmaos_draw::*;

fn main() {
    let mut c = DrawCanvas::with_bg(640, 480, "#101418");
    c.fill_rect(0, 0, 640, 60, Color::from_hex("#1e293b").unwrap());
    c.fill_circle(320, 240, 120, Color::from_hex("#38bdf8").unwrap());
    c.line(0, 0, 639, 479, Color(255, 255, 255));
    c.fill_triangle(
        100,
        400,
        540,
        400,
        320,
        300,
        Color::from_hex("#f472b6").unwrap(),
    );
    let ppm = c.to_ppm();
    if let Some(path) = std::env::args().nth(1) {
        std::fs::write(&path, &ppm).unwrap();
        println!("wrote {path} ({} bytes)", ppm.len());
    } else {
        println!("ppm bytes: {} (use arg for output path)", ppm.len());
    }
}
