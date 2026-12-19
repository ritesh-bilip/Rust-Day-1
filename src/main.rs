fn main() {
    let mut num:u8=5;
    println!("This is store in num {}",num);
    num=50;
    println!("This is store in num {}",num);
    //&str-fixed length-reaad only data segment
    let sentance_literal="Hi Rk!!";//by defualt &str
    println!("This is store in sentance_literal {}",sentance_literal);
    //String-Dynamic string -heap alocation
    let mut sentance_string=String::from("Hi Rk!!");
    sentance_string.push_str(" Backend Developer");
    println!("This is store in sentance_string {}",sentance_string);
    //Tupple
    let emp_info:(&str,u8)=("John Doe", 30);
    // let emp_name=emp_info.0;
    // let emp_age=emp_info.1;

    //destructuring tupple
    let (emp_name,emp_age)=emp_info;
    println!("Employee name is {} and age is {}",emp_name,emp_age);
    hello_world("RK");
    let nm1:i32=10;
    let num2:i32 =20 ;
    let result=add(nm1,num2);
    println!("The sum is {}",result);
}
// snake_case : hello_world
fn hello_world(item:&str){
    println!("Hello World: {}",item);
}
fn add(num1:i32,num2:i32)->i32{
    return num1+num2;
}