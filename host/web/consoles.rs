use common::console::Console;

static CONS: DevtoolsCons = DevtoolsCons {};

struct DevtoolsCons {}

impl Console for DevtoolsCons {
    fn init() {}
    fn name() -> &'static str {
        "cons:devtools"
    }
    fn write(buf: &[u8]) -> usize {
        0
    }
    fn read(buf: &mut [u8]) -> usize {
        0
    }
}

pub fn setup() {}
