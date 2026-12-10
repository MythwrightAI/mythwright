//! What a picture sent for one of the factory's own emoji is, told by its
//! first bytes and never by what the sender said it is: a PNG, a GIF (moving
//! or not), a WebP, or an SVG. Anything else, and anything larger than an
//! emoji needs, is refused in a sentence.
//!
//! An SVG is text and may hold a script; it is only ever drawn as a picture
//! (`<img>`, where nothing in it runs), and served by itself in a sandbox
//! that loads and runs nothing (`api`'s route), as a project's files are.

/// The largest picture an emoji is: drawn at the size of a line's letters,
/// a few hundred kilobytes is more than any needs, moving ones included.
pub const MOST_BYTES: usize = 256 * 1024;

/// How far into an SVG its `<svg` is looked for: past a declaration, a
/// comment and a doctype.
const SVG_WITHIN: usize = 4096;

/// What `picture` is, as a media type, or the sentence it is refused in.
pub fn kind_of(picture: &[u8]) -> Result<&'static str, String> {
    if picture.is_empty() {
        return Err("an emoji needs a picture: send a PNG, GIF, WebP or SVG".to_string());
    }
    if picture.len() > MOST_BYTES {
        return Err(format!(
            "an emoji's picture is {} KB at most, and this is {} KB: make it smaller (it is drawn at the size of \
             the letters around it)",
            MOST_BYTES / 1024,
            picture.len().div_ceil(1024)
        ));
    }
    if picture.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Ok("image/png");
    }
    if picture.starts_with(b"GIF87a") || picture.starts_with(b"GIF89a") {
        return Ok("image/gif");
    }
    if picture.len() >= 12 && &picture[..4] == b"RIFF" && &picture[8..12] == b"WEBP" {
        return Ok("image/webp");
    }
    let begins = &picture[..picture.len().min(SVG_WITHIN)];
    let text = String::from_utf8_lossy(begins.strip_prefix(b"\xef\xbb\xbf").unwrap_or(begins));
    let lower = text.trim_start().to_ascii_lowercase();
    if lower.starts_with('<') && lower.contains("<svg") && std::str::from_utf8(picture).is_ok() {
        return Ok("image/svg+xml");
    }
    Err("an emoji's picture is a PNG, GIF, WebP or SVG, and this is none of them".to_string())
}
