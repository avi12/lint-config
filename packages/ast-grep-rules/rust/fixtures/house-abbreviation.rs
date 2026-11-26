struct Config {
    output_dir: String, // flag
    direction: String,
}

fn load(msg: &str, message: &str) -> usize { // flag
    let tmp = 3; // flag
    let temporary = 4;
    let item_cnt = 5; // flag
    for idx in 0..3 { // flag
        let value = idx;
    }
    message.len() + msg.len()
}

impl Display for Point {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        Ok(())
    }
}

impl std::fmt::Debug for Point {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> Result {
        Ok(())
    }
}

impl Renderer for Point {
    fn fmt(&self) {} // flag
}

impl Point {
    fn fmt(&self) {} // flag
}

fn fmt() {} // flag

impl Point {
    fn as_str(&self) {}
    fn as_mut_str(&mut self) {}
    fn into_boxed_str(self) {}
}

fn name_str() {} // flag
fn as_str_cnt() {} // flag
