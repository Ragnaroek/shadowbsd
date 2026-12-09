use core::marker::PhantomData;

pub struct TeeCons<A, B>(PhantomData<(A, B)>);

pub trait Console {
    fn init();
    fn name() -> &'static str;
    fn write(buf: &[u8]) -> usize;
    fn read(buf: &mut [u8]) -> usize;
}

impl<A: Console, B: Console> Console for TeeCons<A, B> {
    fn init() {
        A::init();
        B::init();
    }

    fn name() -> &'static str {
        "cons:tee"
    }

    fn write(buf: &[u8]) -> usize {
        let a = A::write(buf);
        let b = B::write(buf);
        a.min(b)
    }

    fn read(buf: &mut [u8]) -> usize {
        let n = A::read(buf);
        if n > 0 { n } else { B::read(buf) }
    }
}
