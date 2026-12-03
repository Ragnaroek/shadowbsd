pub trait Console {
    fn init();
    fn name() -> &'static str;
    fn write(buf: &[u8]) -> usize;
    fn read(buf: &mut [u8]) -> usize;
}
