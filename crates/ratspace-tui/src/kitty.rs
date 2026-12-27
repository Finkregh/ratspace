//! Optional graphics for direct terminal sessions. Only overlay an unobscured
//! active app. Pan, overlap and low-bandwidth sessions use Unicode cells.
use crate::View;
use base64::{Engine, engine::general_purpose::STANDARD};
use flate2::{Compression, write::ZlibEncoder};
use ratatui::layout::{Margin, Rect};
use std::{
    io::{self, Write},
    sync::{Arc, Weak},
};

#[derive(Default)]
pub(super) struct Overlay(Option<(Weak<[u8]>, Rect)>);
const ID: u32 = 0x525350;
impl Overlay {
    fn clear(&mut self, out: &mut impl Write) -> io::Result<()> {
        if self.0.take().is_some() {
            write!(out, "\x1b_Ga=d,d=I,i={ID},q=2\x1b\\")?;
        }
        Ok(())
    }
    pub(super) fn draw(&mut self, view: &View) -> io::Result<()> {
        let mut out = io::stdout().lock();
        let image = view
            .regions
            .iter()
            .find(|r| view.kitty_image(r.id))
            .and_then(|r| {
                Some((
                    view.frames.get(&r.id)?.image.as_ref()?,
                    r.area.inner(Margin::new(1, 1)),
                ))
            });
        let Some((img, rect)) = image else {
            self.clear(&mut out)?;
            return out.flush();
        };
        let key = Arc::downgrade(&img.pixels);
        if self
            .0
            .as_ref()
            .is_some_and(|(prev, area)| prev.ptr_eq(&key) && *area == rect)
        {
            return Ok(());
        }
        let mut compressed = ZlibEncoder::new(Vec::new(), Compression::fast());
        compressed.write_all(&img.pixels)?;
        let data = STANDARD.encode(compressed.finish()?);
        self.clear(&mut out)?;
        write!(out, "\x1b7\x1b[{};{}H", rect.y + 1, rect.x + 1)?;
        let mut chunks = data.as_bytes().chunks(4096).peekable();
        let mut first = true;
        while let Some(chunk) = chunks.next() {
            write!(out, "\x1b_G")?;
            if first {
                write!(
                    out,
                    "a=T,i={ID},q=2,f=32,o=z,C=1,s={},v={},c={},r={},",
                    img.width, img.height, rect.width, rect.height
                )?;
                first = false;
            }
            write!(out, "m={};", u8::from(chunks.peek().is_some()))?;
            out.write_all(chunk)?;
            write!(out, "\x1b\\")?;
        }
        write!(out, "\x1b8")?;
        self.0 = Some((key, rect));
        out.flush()
    }
}
impl Drop for Overlay {
    fn drop(&mut self) {
        let mut out = io::stdout().lock();
        let _ = self.clear(&mut out);
        let _ = out.flush();
    }
}
impl View {
    pub(super) fn kitty_image(&self, id: u64) -> bool {
        self.kitty
            && !self.space
            && self.active == id
            && self
                .meta
                .as_ref()
                .is_some_and(|m| m.panes.iter().any(|p| p.id == id && p.graphical))
    }
}
