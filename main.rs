use std::{io, string};
struct Jenis{
    Add:i64,
    Subtraction:i64,
    Multiply:i64,
    Dividen:i64
}

pub trait Hitungan{
     fn Add(&mut self,n:i64);
     fn Subtraction(&mut self,n:i64);
     fn Multiply(&mut self,n:i64);
     fn Dividen(&mut self,n:i64);
    
}
impl Hitungan for Jenis {
    
    fn Add(&mut self,n:i64) {
        let mut array=Vec::<i64>::new();
        let mut num=0;
        for i in 1..n  {
            println!("Input Int-{} :",i);
            let mut input=String::new();
            io::stdin().read_line(&mut input).expect("error");
            let number:i64=input.trim().parse().expect("error number input");
            array.push(number);}
        for i in 0..array.len()  {
            num+=array[i]
        }
        self.Add=num;
        println!("Result Add :{}",self.Add)
    }
    fn Subtraction(&mut self,n:i64) {
        let mut array=Vec::<i64>::new();
        let mut num=0;
        for i in 1..n{
            println!("Input Int-{}",i);
            let mut input=String::new();
            io::stdin().read_line(&mut input).expect("error");
            let number:i64=input.trim().parse().expect("error number input");
            array.push(number);
        }
        for i in 0..array.len(){
            num+=array[i]
        }
        self.Subtraction=num;
        println!("Result Substraction :{}",self.Subtraction);
    }
    fn Multiply(&mut self,n:i64) {
        
    }
    fn Dividen(&mut self,n:i64) {
        
    }
}
fn main() {
   let line="=".repeat(60);
   let space=" ".repeat(15);
   while true { 
   println!("{}",line);
   println!("{}CALCULATOR",space);
   println!("{}",line);
   println!("1.Add\n2.Subtraction\n3.Multiply\n4.Dividen")
   }

}
