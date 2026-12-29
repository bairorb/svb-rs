//! Single-client synchronous WebAssembly ABI. Host must copy outputs before the next call.
use std::cell::RefCell;
use svb_rs::{decode, MAX_FILE};
#[derive(Default)]
struct State {
    width: u32,
    height: u32,
    input: Vec<u8>,
    output: Vec<u8>,
    meta: String,
    error: String,
}
thread_local! {static STORE:RefCell<State>=RefCell::new(State::default());}
#[no_mangle]
pub extern "C" fn reserve(n: usize) -> *mut u8 {
    if n == 0 || n > MAX_FILE {
        return std::ptr::null_mut();
    }
    STORE.with(|cell| {
        let mut s = cell.borrow_mut();
        s.input.resize(n, 0);
        s.input.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn render(side: u32) -> *const u8 {
    STORE.with(|cell| {
        let mut s = cell.borrow_mut();
        s.error.clear();
        s.meta.clear();
        s.output.clear();
        let result = decode(&s.input).and_then(|scene| {
            let pix = scene.render(side)?;
            Ok((pix, scene.generator))
        });
        match result {
            Ok((pix, metadata)) => {
                s.meta = metadata.unwrap_or_default();
                s.width = pix.width();
                s.height = pix.height();
                s.output = pix.take();
                // ImageData takes straight RGBA.
                for p in s.output.chunks_exact_mut(4) {
                    let alpha = p[3] as u32;
                    if alpha != 0 && alpha < 255 {
                        for c in &mut p[..3] {
                            *c = (((*c as u32) * 255 + alpha / 2) / alpha).min(255) as u8
                        }
                    }
                }
                s.output.as_ptr()
            }
            Err(err) => {
                s.error = err.to_string();
                std::ptr::null()
            }
        }
    })
}
#[no_mangle]
pub extern "C" fn message() -> *const u8 {
    STORE.with(|c| {
        let s = c.borrow();
        if s.error.is_empty() {
            s.meta.as_ptr()
        } else {
            s.error.as_ptr()
        }
    })
}
#[no_mangle]
pub extern "C" fn length() -> usize {
    STORE.with(|c| {
        let s = c.borrow();
        if s.error.is_empty() {
            s.meta.len()
        } else {
            s.error.len()
        }
    })
}

#[no_mangle]
pub extern "C" fn width() -> u32 {
    STORE.with(|s| s.borrow().width)
}
#[no_mangle]
pub extern "C" fn height() -> u32 {
    STORE.with(|s| s.borrow().height)
}
