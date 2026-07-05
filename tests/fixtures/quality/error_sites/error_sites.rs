use std::error::Error;

use crate::error::{ElicitDocError, ElicitDocResult};

fn foreign_map_err() -> ElicitDocResult<()> {
    std::fs::read_to_string("x").map_err(|e| ElicitDocError::io(e.to_string()))?;
    Ok(())
}

fn propagate_internal(x: ElicitDocResult<()>) -> ElicitDocResult<()> {
    x?;
    Ok(())
}

fn return_internal() -> ElicitDocResult<()> {
    return Err(ElicitDocError::invariant("bad"));
}

fn if_let_foreign(r: Result<i32, std::io::Error>) -> ElicitDocResult<()> {
    if let Err(e) = r {
        return Err(ElicitDocError::io(e.to_string()));
    }
    Ok(())
}

fn match_foreign(r: Result<i32, Box<dyn Error>>) -> ElicitDocResult<()> {
    match r {
        Err(e) => return Err(ElicitDocError::io(e.to_string())),
        Ok(_) => Ok(()),
    }
}

fn option_to_err(x: Option<i32>) -> ElicitDocResult<i32> {
    x.ok_or_else(|| ElicitDocError::invariant("missing"))
}
