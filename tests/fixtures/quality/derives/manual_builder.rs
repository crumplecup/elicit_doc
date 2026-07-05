struct Message {
    text: String,
}

struct MessageBuilder {
    text: String,
}

impl MessageBuilder {
    pub fn text(mut self, text: String) -> Self {
        self.text = text;
        Self { ..self }
    }

    pub fn build(self) -> Message {
        Message { text: self.text }
    }
}
