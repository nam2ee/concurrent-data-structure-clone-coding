use core::mem::{self, MaybeUninit};
use core::ptr;
use core::sync::atomic::Ordering::*;
use std::sync::atomic;

use crossbeam_epoch::{Atomic, Owned, Shared};


#[derive(Debug)]
pub struct Stack<T> {
    head: Atomic<Node<T>>, // Atomic can be null ptr! 
}

#[derive(Debug)]
struct Node<T> {
    data: MaybeUninit<T>, // Alert: this data can be null. 
    next: *const Node<T>,
}


unsafe impl<T: Send> Send for Stack<T> {}
unsafe impl<T: Send> Sync for Stack<T> {}


impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Stack<T>{
    pub fn new() -> Self{
        Self{
            head: Atomic::null()
        }
    }

    pub fn push(&self, t:T) {
        let mut node = Owned::new(Node{
            data: MaybeUninit::new(t),
            next: ptr::null()
        }); // Marked as isn't revealed concurrent space yet. 

        let guard = unsafe { crossbeam_epoch::unprotected() }; // because there is not any deref for head var. 
        let mut head = self.head.load(Relaxed, guard);

        loop{
            node.next = head.as_raw();

            match self 
                    .head
                    .compare_exchange(head, node, Release, Relaxed, guard)
            {
                Ok(_) => break,
                Err(e) =>{
                    head =  e.current; // the unexpected value at the moment
                    node = e.new; // failed value to store
                }
            }
        }
    } 

    pub fn pop(&self) -> Option<T>{
        let mut guard = crossbeam_epoch::pin();
        

        loop {
            let mut head = self.head.load(Acquire, &guard);
            let tmp = unsafe { head.as_ref() }.unwrap();
            let next = Shared::from(tmp.next); // marked as the data is already revealed to concurrent space.
            
            if self
            .head
            .compare_exchange(head, next , Relaxed, Relaxed, &guard) 
            .is_ok(){

                let result = unsafe { tmp.data.assume_init_read() };

                unsafe { guard.defer_destroy(head)}; 
                /*
                lazy destruction 
                Example; 
                Thread A                 Thread B 
                                         head = self.head.load;
                instant drop(head)      
                                        let tmp = unsafe{head.as_ref}    //!! Dangling Pointer 

                 */

                return Some(result);
            }

            guard.repin();

        }

    } 


    pub fn is_empty(&self) -> bool {
        let guard = crossbeam_epoch::pin();
        self.head.load(Acquire, &guard).is_null()
    }

}
