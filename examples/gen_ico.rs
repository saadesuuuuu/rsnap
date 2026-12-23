#[path = "../src/logo.rs"]
mod logo;

use std::fs;
use std::path::Path;

fn encode_bmp_dib_bgra(rgba: &[u8], size: usize) -> Vec<u8> {
    let mut dib = Vec::with_capacity(40 + size * size * 4 + size * ((size + 31) / 32 * 4));

    // BITMAPINFOHEADER (40 bytes)
    dib.extend_from_slice(&40u32.to_le_bytes()); // biSize
    dib.extend_from_slice(&(size as i32).to_le_bytes()); // biWidth
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // biHeight (color + AND mask)
    dib.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    dib.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    dib.extend_from_slice(&0u32.to_le_bytes()); // biCompression (BI_RGB)
    dib.extend_from_slice(&((size * size * 4) as u32).to_le_bytes()); // biSizeImage
    dib.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    dib.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    dib.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    // Bottom-up straight BGRA pixel data (ICO 32-bit icons expect non-premultiplied BGRA)
    for y in (0..size).rev() {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            dib.push(rgba[idx + 2]); // B
            dib.push(rgba[idx + 1]); // G
            dib.push(rgba[idx]);     // R
            dib.push(rgba[idx + 3]); // A
        }
    }

    // 1-bpp AND mask (row-aligned to 4 bytes)
    let mask_row_bytes = (size + 31) / 32 * 4;
    for y in (0..size).rev() {
        let mut row = vec![0u8; mask_row_bytes];
        for x in 0..size {
            let a = rgba[(y * size + x) * 4 + 3];
            if a < 16 {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        dib.extend_from_slice(&row);
    }

    dib
}

fn main() {
    let sizes = [16usize, 24, 32, 48, 64, 128, 256];
    let mut images: Vec<(usize, Vec<u8>)> = Vec::with_capacity(sizes.len());

    for &sz in &sizes {
        let rgba = logo::rasterize_logo_rgba(sz, 0.0);
        let dib = encode_bmp_dib_bgra(&rgba, sz);
        images.push((sz, dib));
    }

    let mut ico = Vec::new();
    // ICONDIR header (6 bytes)
    ico.extend_from_slice(&0u16.to_le_bytes()); // idReserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // idType = 1 (icon)
    ico.extend_from_slice(&(images.len() as u16).to_le_bytes()); // idCount

    let mut offset = 6u32 + (images.len() as u32) * 16u32;
    for (sz, data) in &images {
        let dim = if *sz >= 256 { 0u8 } else { *sz as u8 };
        ico.push(dim); // bWidth
        ico.push(dim); // bHeight
        ico.push(0);   // bColorCount
        ico.push(0);   // bReserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // wPlanes
        ico.extend_from_slice(&32u16.to_le_bytes()); // wBitCount
        ico.extend_from_slice(&(data.len() as u32).to_le_bytes()); // dwBytesInRes
        ico.extend_from_slice(&offset.to_le_bytes()); // dwImageOffset
        offset += data.len() as u32;
    }

    for (_, data) in &images {
        ico.extend_from_slice(data);
    }

    let out_path = Path::new("assets/rsnap.ico");
    fs::write(out_path, &ico).expect("failed to write assets/rsnap.ico");
    println!("Wrote {} ({} bytes, {} sizes)", out_path.display(), ico.len(), sizes.len());
}
