use sys::HostIf;

pub struct WebHost;

impl HostIf for WebHost {
    fn abi_version() -> u32 {
        sys::HOSTIF_ABI_VERSION
    }

    fn cons_write(buf: &[u8]) -> usize {
        0
    }

    fn cons_read(buf: &mut [u8]) -> usize {
        0
    }
}

#[unsafe(no_mangle)]
pub fn __host_cons_write(buf: &[u8]) -> usize {
    WebHost::cons_write(buf)
}

#[unsafe(no_mangle)]
pub fn __host_cons_read(buf: &mut [u8]) -> usize {
    WebHost::cons_read(buf)
}
