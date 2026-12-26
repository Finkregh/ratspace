//! Enforce limits and wire contracts before mutating a source or delivering a batch.
use super::{Kind, PortSpec, RpcError, Value};
use ratspace_component::ports::TERMINAL_OUTPUT;

pub(super) const MAX_PORTS: usize = 32;

fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

pub(super) fn infer(params: &Value, kind: Kind) -> &'static str {
    let value = if params["batch"] == true {
        &params["data"][0]
    } else {
        &params["data"]
    };
    match value {
        Value::String(_) => "string",
        Value::Bool(_) => "bool",
        Value::Null if kind == Kind::Signal => "unit",
        Value::Number(_) => "number",
        _ => "json",
    }
}

pub(super) fn spec(port: &PortSpec, input: bool) -> Result<(), RpcError> {
    if !identifier(&port.name) || !identifier(&port.ty) {
        return Err(RpcError::invalid("invalid port name or type"));
    }
    if let Some(program) = super::program_port(&port.name)
        && (!input || *port != program.spec())
    {
        return Err(RpcError::invalid("program ports are read-only"));
    }
    if (port.name == "terminal.output" || port.ty == "bytes")
        && !(input && *port == TERMINAL_OUTPUT.spec())
    {
        return Err(RpcError::invalid(
            "terminal.output is a read-only byte stream",
        ));
    }
    Ok(())
}

pub(super) fn ports(list: &[PortSpec], input: bool) -> Result<(), RpcError> {
    if list.len() > MAX_PORTS {
        return Err(RpcError::invalid("too many ports"));
    }
    for (index, port) in list.iter().enumerate() {
        spec(port, input)?;
        if list[..index].iter().any(|prev| prev.name == port.name) {
            return Err(RpcError::invalid("duplicate port name"));
        }
    }
    Ok(())
}

pub(super) fn samples(port: &PortSpec, data: Value, batch: bool) -> Result<Vec<Value>, RpcError> {
    let values = match (batch, data) {
        (false, data) => vec![data],
        (true, Value::Array(items))
            if port.kind == Kind::Stream && (1..=64).contains(&items.len()) =>
        {
            items
        }
        _ => {
            return Err(RpcError::invalid(
                "a stream batch must contain 1 to 64 samples",
            ));
        }
    };
    for data in &values {
        let valid = match port.ty.as_str() {
            "bool" => data.is_boolean(),
            "string" => data.is_string(),
            "number" => data.is_number(),
            "i64" => data.is_i64(),
            "u64" => data.is_u64(),
            "unit" => data.is_null(),
            // Custom contracts are decoded by the receiving SDK.
            _ => true,
        };
        if !valid {
            return Err(RpcError::invalid("payload does not match the port type"));
        }
        if data.to_string().len() > 8192 {
            return Err(RpcError::invalid("each sample must fit in 8 KiB"));
        }
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratspace_component::ports::Port;

    #[test]
    fn declarations_are_bounded_and_unambiguous() {
        let port = Port::<String>::state("file").spec();
        assert!(ports(&[port.clone(), port], true).is_err());
        assert!(ports(&[Port::<()>::signal("").spec()], false).is_err());
        assert!(ports(&[TERMINAL_OUTPUT.spec()], true).is_ok());
        assert!(ports(&[TERMINAL_OUTPUT.spec()], false).is_err());
        assert!(
            samples(
                &Port::<String>::state("file").spec(),
                Value::String("x".repeat(8192)),
                false
            )
            .is_err()
        );
    }
}
