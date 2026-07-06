use crate::error::{ElicitDocError, ElicitDocResult};

fn stringify_foreign() -> ElicitDocResult<()> {
    std::fs::read_to_string("x").map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
    })?;
    Ok(())
}

fn discard_typed() -> ElicitDocResult<()> {
    std::fs::read_to_string("x").map_err(|e| ElicitDocError::invariant(e.to_string()))?;
    Ok(())
}

fn if_let_discard(r: Result<i32, std::io::Error>) -> ElicitDocResult<()> {
    if let Err(e) = r {
        return Err(ElicitDocError::invariant(e.to_string()));
    }
    Ok(())
}

fn preserved() -> ElicitDocResult<()> {
    std::fs::read_to_string("x")?;
    Ok(())
}
