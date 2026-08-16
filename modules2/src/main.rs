mod config;
mod routes;
use routes::route_1;
use routes::route_2;

fn main(){
    println!("main");
    config::config();
    route_1::route1();
    route_2::route2();
}