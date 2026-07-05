pub struct OpenDto {
    pub id: u32,
    pub name: String,
}

struct Closed {
    id: u32,
}

pub struct TupleOpen(pub i32, pub String);

struct TupleClosed(i32, String);
