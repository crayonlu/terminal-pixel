mod image_renderer;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: terminal-pixel <image-path>");
        std::process::exit(1);
    }
    if let Err(e) = image_renderer::render_image(&args[1]) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
