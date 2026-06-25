//SB666
//Global error handler 
//Function and thread error will be handled in a different way 
#[macro_export]
macro_rules! ffi_catch_unwind{
    ($body:expr)=>{{

        let result :$crate::ffi::result::FfiResult = match std::panic::catch_unwind({
            std::panic::AssertUnwindSafe(||$body)
        }){
            Ok(val)=>val,
            Err(_panic_payload)=>{
                eprintln!("Gunam panic caught at FFI boundary - Returning FFI result panic");
                $crate::ffi::result::FfiResult::Panic
            }
        };
        result
    }}
}

pub fn spawn_isolated<F, R>(f: F) -> std::thread::JoinHandle<Option<R>>
where 
 F: FnOnce()-> R + Send + 'static,
 R: Send + 'static,
 {
    std::thread::spawn(move||{
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)){
            Ok(result)=>Some(result),
            Err(_)=>{
                    eprintln!("[Gunam] Panic in spawned thread — discarding result");
                None
            }
        }
    })
 }
