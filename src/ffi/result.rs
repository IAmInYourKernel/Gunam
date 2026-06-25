


#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[repr(C)] 

pub enum FfiResult{
    Success=1,
    Panic=0,
    NullPointer=2,
    InvalidState=3,
}



