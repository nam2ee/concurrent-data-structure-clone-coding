use std::sync::{Arc, Mutex};
mod treibers;

#[tokio::main]
async fn main() {
    let mut v =  Arc::new(Mutex::new(vec![1,2,34,5]));

    let v1 = v.clone();
    let h1 = tokio::spawn( async move{
        let mut x =v1.lock().unwrap();
        x.push(1);     
    });

    let v2 = v.clone();
    let h2 = tokio::spawn( async move{
        let mut x =v2.lock().unwrap();
        x.push(1);
    });


    tokio::join!(h1,h2);

}
