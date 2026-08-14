
fn main(){
println!("Basic of rust");
let mut x:i32=5;
let y:i32=10;


println!("{}",x+y);
println!("{}",x-y);
println!("{}",x*y);
// to mutate a variable use mut let x=10 doesnt work here otherwise
x=20;
println!("{}",x/y);
println!("{}",x%y);


// In rust :: is associated functons, for example String::new() used to access new() of String type.
// In rust s="hello" is of type &str, it doesnt create a string. You need String::from().
let mut s=String::new();
s=String::from("Hello");
s.push_str("world");
print!("{}",s);


//control flow
let check:bool=greater(x);
println!("{}",check);


//loops
let mut x=10;
loop {
  if x==1{
    println!("breaking");
    break;
  }
  x-=1;
  println!("{}",x);
}

// same with while loops.

// for loops
for i in 1..10{
    if i==2{
        continue;
    }
    else{
     println!("{}",i);
    }
}

// for with iterator
let names = ["Bob", "Frank", "Ferris"];
for (k,v) in names.iter().enumerate(){
     println!("{}{}",k,v);
}

}


fn greater(x:i32) ->bool{
   if x>5{
       return true;
   }
   else if x==5{
       return false;;
   }
   else{
       return false;
   }
}

