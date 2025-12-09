use stringify_with_line_num::stringify_with_line_num;

#[stringify_with_line_num(MY_SOURCE)]
fn self_introduction() {
    let _ = {
        println!("nested");
        let _ = {
            println!("deeply nested");
            42
        };
        42
    };

    println!("self_introduction:\n{}", MY_SOURCE);
}

fn main() {
    self_introduction();
}
