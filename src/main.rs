fn greet_world() {
    let southren_germay = "Grüß Gott!";
    let chinese = "世界, 你好！";
    let english = "Hello, World!";
    let regions = [southren_germay, chinese, english];
    for region in regions {
        println!("{}", &region);
    }
}

fn main() {
    greet_world();
}
