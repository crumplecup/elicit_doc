struct Config {
    host: String,
    port: u16,
}

impl Config {
    pub fn with_host(&mut self, host: String) {
        self.host = host;
    }
}
