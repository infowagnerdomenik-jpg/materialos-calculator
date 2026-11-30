//! Gemeinsame Hilfen der C-Schnittstellen: Texte kommen als UTF-8 (Zeiger + Länge) und gehen in einen
//! Puffer der Brücke. Lesefunktionen liefern die nötige Länge; ist der Puffer zu klein, ruft die Brücke
//! mit passender Größe noch einmal auf. −1 heißt „gibt es nicht“.

/// Text aus einem Zeiger der Brücke (ungültiges UTF-8 oder kein Text → leer).
pub(crate) unsafe fn text<'a>(ptr: *const u8, len: u32) -> &'a str {
    if ptr.is_null() || len == 0 {
        return "";
    }
    std::str::from_utf8(unsafe { std::slice::from_raw_parts(ptr, len as usize) }).unwrap_or("")
}

/// Schreibt `text` in den Puffer (so viel hineinpasst) und liefert die volle Länge in Bytes.
pub(crate) unsafe fn write(text: &str, buf: *mut u8, cap: u32) -> i64 {
    let bytes = text.as_bytes();
    if !buf.is_null() {
        let n = bytes.len().min(cap as usize);
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf, n) };
    }
    bytes.len() as i64
}
