use crate::consoles::DevtoolsCons;
use common::console::Console;

#[unsafe(no_mangle)]
pub fn __host_cons_write(buf: &[u8]) -> usize {
    DevtoolsCons::write(buf)
}

#[unsafe(no_mangle)]
pub fn __host_cons_read(buf: &mut [u8]) -> usize {
    DevtoolsCons::read(buf)
}
