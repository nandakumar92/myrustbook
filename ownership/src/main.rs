fn main(){
  
  let x=5;// x is owner here;
  // let x=6 // x is not mutable so cannot be changed
  let y=x; //integers implement copy trait so they can be assigned like this. both x and y are in scope.
  println!("{}",x);
  println!("{}",y);

  // strings
  let x= String::from("hello");// x is owner here;
  // let x=6 // x is not mutable so cannot be changed
  let y=x; // strings do not implement copy trait , ownersip is moved x goes out of scope.
  //println!("{}",x); this will throw error.
  println!("{}",y);

  //references
//   let x=String::from("hello");
//   let y=&x; //y is referring to x or borrowing value of x. 
//   println!("{}",y);
  // while borrowing it cannot modify since its not a mutable reference.
//   y.push_str("world");

  //mutable references
  let mut x1=String::from("hello");
  let y1=&mut x1; //mutable reference.
  y1.push_str("world");
  //both x and y are in scope. since y1 borrows x1 all further x1 should only come after complete use y1. If 
  // x1 is used before y1 again it wont compile. below doesnt work since y1 is actively borowing mutable reference.
  //   println!("{}",x1);
  //   println!("{}",y1);
  
  // below works 
   println!("{}",y1);
   println!("{}",x1);

    
   let val=String::from("hello");
   println!("{}",val);
   let d=check(val);
   //val goes out scope ownership moved to funciton. below will throw error.
  //  println!("{}",val);

   // but brelow works since for int copy trait is implemented

   let val=5;
   println!("{}",val);
   let d=check2(val);
   //val goes out scope ownership moved to funciton. below will throw error.
   println!("{}",val);

   // in order to continue using the string after passing to the funciton we can use references
   let val=String::from("hello");
   println!("{}",val);
   let d=check3(&val);
   println!("{}",val);

   // at any given point there can be only one valid mutable reference, not multiple to same variable. 
   // below not allowed.
  //  let mut x=10;
  //  let y=&mut x;
  //  let z=&mut x;
  //  println!("{}",y);
  //  println!("{}",z);

   // if one mutable reference goes out of scope then fine. 

   let mut x=10;
   {
    let y=&mut x;
    println!("{}",y);
   }
   // y goes out of scope
   let z=&mut x;
   println!("{}",z);

   // dangling reference. A type where we return back refer to local variable created inside function and return that reference.
   // varaible goes out of scope and its invalid. 
  //  let d=check4();

  // At any given point there can be only one mutable reference or any number of immutable reference.
  // All references must be valid. 

  // We cannot also combine mutable and immutable reference. Regardless of int or string. Below both give errors.

  // let mut x=String::from("hello");
  // let y=&x;
  // let z=&mut x;
  // println!("{}",y);

  // let mut x=5;
  // let y=&x;
  // let z=&mut x;
  // println!("{}",y);

  // if y goes out of scope here we can use. 

  let mut x=5;
  {
    let y=&x;
    println!("{}",y);
  }
  let z=&mut x;
 

}
// all variables in main  go out of scope here.


fn check(value:String)->String{
   value
}
// value goes out of scope here after reuturned, ownsership is trasnfered back.


fn check2(value:u32)->u32{
   value
}
// value goes out of scope here after reuturned, ownsership is trasnfered back.


fn check3(value:&str)->&str{
   value
}
// value goes out of scope here after reuturned, ownsership is trasnfered back.

// fn check4()->&str{
//    let s=String::from("hello");
//    &s
// }