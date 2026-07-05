//! Icon pipeline (PROJECT_SPEC §8): `resources/app.svg` (source of truth)
//! → rasterize each size with `resvg` → pack into multi-res `resources/app.ico`.
//!
//! Run after changing the SVG:
//! ```text
//! cargo run -p nib-app --example gen_icon
//! ```
//! `app/build.rs` embeds the resulting `.ico` into `nib.exe`.

use std::fs;
use std::path::PathBuf;

/// Required sizes per spec §8: taskbar (16) up to installer tile (256).
const SIZES: [u32; 5] = [16, 24, 32, 48, 256];

fn main() {
    let resources = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources");
    let svg_path = resources.join("app.svg");
    let ico_path = resources.join("app.ico");

    let svg_data = fs::read(&svg_path).expect("read app.svg");
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(&svg_data, &options).expect("parse app.svg");

    let mut dir = ico::IconDir::new(ico::ResourceType::Icon);
    for size in SIZES {
        let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).expect("allocate pixmap");
        let scale = size as f32 / tree.size().width();
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        let png = pixmap.encode_png().expect("encode png");
        let image = ico::IconImage::read_png(&png[..]).expect("decode png");
        // Convention: BMP entries for the small sizes, PNG for 256 (smaller
        // file, and every Windows version Nib targets supports it).
        let entry = if size == 256 {
            ico::IconDirEntry::encode_as_png(&image)
        } else {
            ico::IconDirEntry::encode_as_bmp(&image)
        }
        .expect("encode ico entry");
        dir.add_entry(entry);
    }

    let file = fs::File::create(&ico_path).expect("create app.ico");
    dir.write(file).expect("write app.ico");
    println!("wrote {} (sizes {:?})", ico_path.display(), SIZES);
}
