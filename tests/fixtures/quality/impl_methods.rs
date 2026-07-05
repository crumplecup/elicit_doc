struct Widget;

impl Widget {
    pub fn inherent_missing(&self) {}

    #[instrument]
    pub fn inherent_ok(&self) {}
}

trait Greeter {
    fn greet(&self);
}

impl Greeter for Widget {
    fn greet(&self) {}

    #[tracing::instrument]
    fn traced_greet(&self) {}
}

use tracing::instrument;
