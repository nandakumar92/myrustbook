pub fn name()->String{
    return String::from("New Hotel");
}

pub fn order(x:String)->String{
    let y= super::orders::create_order(x);
    y
}