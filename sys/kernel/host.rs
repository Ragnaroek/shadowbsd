// Kernel definition of host function and interface.
// All functions here will be resolved by a host
// implementation at link time.
unsafe extern "Rust" {
    pub safe fn __host_cons_write(buf: &[u8]) -> usize;
    pub safe fn __host_cons_read(buf: &mut [u8]) -> usize;
}
