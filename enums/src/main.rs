// Enums help create data type with options. Structs provide data , in enums we define possible values.
fn main(){
    enum IP{
        ipv4,
        ipv6
    }
    // instances can be of any type in IP.
    let ip1=IP::ipv4;
    //defining enum with data types
    enum IP2{
        ipv4(String),
        ipv6(String)
    }
     let ip1=IP2::ipv4(String::from("0000"));

     //option enum pre defined in standlard library helpes handles none cases and forces to implement. Rust doesnt have null issues.
    //  enum Option<t>{
    //     some<t>,
    //     None
    //  }
    // options enaum is invoked with some(). 
    let x:Option<u32>=Some(5);
    // this is not the same as u32, we cannot do x+y. To get value we need match pattern. 
    // match expression returns a value and both arms should return same type.
    match x{
        Some(value)=>println!("{}",value),
        None => ()
    }

    // match with enums
    enum Cash{
       dollar(u32),
       pound(u32),
       cad(u32),
       aud(u32)
    }

    let x=Cash::dollar(100);
    let y=Cash::pound(100);
    match x{
        Cash::dollar(val)=>println!("{} dollars",val),
        Cash::pound(val)=>println!("{} pounds",val),
        _ =>println!("others"),
    };
    // since mathc returns, it can be assigned to variable
    let x=Some(20);
    let y=match x{
        Some(val)=>val,
        None=>0
    };
    println!("{}",y);
    // match with placeholders
    let x=Cash::aud(100);
    match x{
        Cash::dollar(val) => println!("{} dollars",val),
        _ =>println!("others"),
    }

    // enum values can also be acccesed via if let. If let can run only what is needed its not exhaustive lilke match
    let x=Cash::dollar(100);
    let y=Cash::pound(100);
    if let Cash::dollar(val)=x{
        println!("{}",val);
    }

    if let Cash::dollar(val)=y{
        println!("{}",val);
    }
    else{
        println!("not dollar");
    }
    
}