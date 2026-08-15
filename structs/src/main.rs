fn main(){
 
 println!("learning structs");

// structs can combine multiple data types with named variables. Unlike tuples, we can access by name and its easy to know what values tie to what names.

struct User{
    name: String,
    email: String,
    age: u32,
    balance: u32
}

// instantiate struct
let user1=User{
    name: String::from("abc"),
    email: String::from("abc@gmail.com"),
    age: 30,
    balance:500
};

println!("{}",user1.name);

// using another struct to create another instance
let user2=User{
     email: String::from("bcd@gmail.com"),
     ..user1
};
println!("{}",user2.name);
println!("{}",user2.email);

// build strcut with functions
let user3=build_usr(String::from("bcd"),String::from("bcd@gmail.com"));
println!("{}",user3.name);
println!("{}",user3.age);
fn build_usr(name:String, email:String)->User{
   User{name,
    email,
    age: 10, //default
    balance:0 //default
   }
}

// strucuts are better than tuples when we neednaed entities.
struct Rectange{
    length:u32,
    width:u32
}

let rec1=Rectange{
    length:10,
    width:5
};
println!("{}",area(rec1));

fn area(rec:Rectange)->u32{
    rec.length*rec.width
}

//prtinting structs
#[derive(Debug)]
struct Rectange2{
    length:u32,
    width:u32
}
let rec2=Rectange2{
    length:10,
    width:5
};
println!("{rec2:?}");

// Implementing methods with impl
struct Rectangle3{
     length:u32,
    width:u32
}
// implement its methods
impl Rectangle3{
    fn area(&self)->u32{
        self.length*self.width

    }
}

let rec3=Rectangle3{
    length:10,
    width:5
};
println!("{}",rec3.area());

// strcut refering another strcut in its method using other.
impl Rectangle3{
    fn compare(&self, other:&Rectangle3)->bool{
        self.length>other.length && self.width>other.width

    }
}

let rec4=Rectangle3{
    length:5,
    width:2
};
println!("{}",rec3.compare(&rec4));

//associated functions done need &self. The dont need any insantiation of the struct.
impl Rectangle3{
    fn square(size:u32)->Self{
        Self{
            length:size,
            width:size
        }
    }
}

let rec5=Rectangle3::square(5);
println!("{}",rec5.area());

}



