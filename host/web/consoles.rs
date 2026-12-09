use common::console::Console;

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn js_console_log(ptr: *const u8, len: usize);
}

pub struct DevtoolsCons {}

impl Console for DevtoolsCons {
    fn init() {}
    fn name() -> &'static str {
        "cons:devtools"
    }
    fn write(buf: &[u8]) -> usize {
        unsafe {
            js_console_log(buf.as_ptr(), buf.len());
        }
        buf.len()
    }
    fn read(buf: &mut [u8]) -> usize {
        0
    }
}

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn js_pre_write(ptr: *const u8, len: usize);
}

pub struct PreCons {}

impl Console for PreCons {
    fn init() {}
    fn name() -> &'static str {
        "cons:pre"
    }
    fn write(buf: &[u8]) -> usize {
        unsafe {
            js_pre_write(buf.as_ptr(), buf.len());
        }
        buf.len()
    }
    fn read(buf: &mut [u8]) -> usize {
        0
    }
}
