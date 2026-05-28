pub struct Path {
    pub prefix: String,
}

impl Path {
    pub fn define(&self, add_path: String) -> String {
        self.prefix.to_owned() + &add_path
    }
}
