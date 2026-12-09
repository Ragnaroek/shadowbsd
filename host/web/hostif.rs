use crate::consoles::{DevtoolsCons, PreCons};
use common::console::Console;

#[unsafe(no_mangle)]
pub fn __host_cons_write(buf: &[u8]) -> usize {
    //DevtoolsCons::write(buf)
    PreCons::write(buf)
}

#[unsafe(no_mangle)]
pub fn __host_cons_read(buf: &mut [u8]) -> usize {
    DevtoolsCons::read(buf)
}
