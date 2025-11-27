fn main() {
    println!("Hello, world!");
}

mod my_smart_pointer {
    use std::marker::PhantomData;
    use std::ptr::NonNull;

    struct RcInner<T> {
        data: T,
        ref_counter: usize,
    }

    pub struct MyRc<T> {
        ptr: NonNull<RcInner<T>>,
        _marker: PhantomData<RcInner<T>>,
    }

    impl<T> MyRc<T> {
        fn new(d: T) -> Self {
            let inner = RcInner {
                data: d,
                ref_counter: 1,
            };

            let heap_box = Box::new(inner);

            let raw_ptr = Box::into_raw(heap_box);

            let ptr = unsafe { NonNull::new_unchecked(raw_ptr) };

            MyRc {
                ptr,
                _marker: PhantomData,
            }
        }

        pub fn strong_count(&self) -> usize {
            let data = unsafe { self.ptr.as_ref() };

            data.ref_counter
        }
    }
}
