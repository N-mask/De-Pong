
fn main(){
    let mut x = 10;
    add(&mut x);
    println!("{x}");

}

fn add(x:&mut i32){
    *x += 1;
}