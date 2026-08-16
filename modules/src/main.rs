mod restaurants;

use restaurants::restaurants as other_restaurants;
fn main(){

    let x=other_restaurants::name();
    println!("{}",x);
    let y:String=other_restaurants::order(String::from("pizza"));
    println!("{}",y);

}