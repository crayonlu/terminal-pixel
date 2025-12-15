use std::io;
use std::path::Path;

use crossterm::style::{Print, ResetColor, SetForegroundColor};
use crossterm::style::Color as CrosstermColor;
use crossterm::{cursor, execute, terminal};
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView};

pub fn render_image<P: AsRef<Path>>(path: P) -> io::Result<()> {
    let img = image::open(path).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    let (term_width, term_height) = terminal::size()?;
    let target_width = term_width as u32;
    let aspect_fix = 0.55_f32;
    let (orig_width, orig_height) = img.dimensions();
    let scaled_height = (orig_height as f32 / orig_width as f32 * target_width as f32 * aspect_fix) as u32;
    let target_height = scaled_height.min(term_height as u32);
    let resized = resize_image(img, target_width, target_height);
    draw_image(&resized)?;
    Ok(())
}

fn resize_image(img: DynamicImage, width: u32, height: u32) -> DynamicImage {
    DynamicImage::ImageRgba8(image::imageops::resize(
        &img.to_rgba8(),
        width,
        height,
        FilterType::Triangle,
    ))
}

fn draw_image(img: &DynamicImage) -> io::Result<()> {
    let mut stdout = std::io::stdout();
    execute!(stdout, cursor::MoveTo(0, 0))?;
    let (w, h) = img.dimensions();
    for y in 0..h {
        for x in 0..w {
            let pixel = img.get_pixel(x, y);
            let r = pixel[0];
            let g = pixel[1];
            let b = pixel[2];
            execute!(stdout, SetForegroundColor(CrosstermColor::Rgb { r, g, b }), Print("#"))?;
        }
        execute!(stdout, ResetColor, Print("\r\n"))?;
    }
    execute!(stdout, ResetColor)?;
    Ok(())
}


