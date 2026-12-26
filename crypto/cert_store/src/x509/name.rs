//!

use crate::x509::asn1;
use crate::x509::x509_types::{Certificate, Error};

/// DN_Attribute_Type are the distinguished-name attribute types known by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DN_Attribute_Type {
    /// Common Name (2.5.4.3).
    Common_Name,
    /// Country (2.5.4.6).
    Country,
    /// Locality (2.5.4.7).
    Locality,
    /// State or Province (2.5.4.8).
    State_Or_Province,
    /// Organization (2.5.4.10).
    Organization,
    /// Organizational Unit (2.5.4.11).
    Organizational_Unit,
    /// Serial Number (2.5.4.5).
    Serial_Number,
    /// Any other attribute; its OID is in `oid`.
    Other,
}

/// DN_Attribute is one relative distinguished name attribute.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DN_Attribute {
    /// type is the attribute type.
    pub r#type: DN_Attribute_Type,
    /// value is the attribute value.
    pub value: String,
    /// oid is the raw attribute-type OID content octets when type is Other.
    pub oid: Vec<u8>,
}

impl Default for DN_Attribute_Type {
    fn default() -> Self {
        return DN_Attribute_Type::Other;
    }
}

pub(crate) const OID_AT_CN: &[u8] = &[0x55, 0x04, 0x03];
pub(crate) const OID_AT_C: &[u8] = &[0x55, 0x04, 0x06];
pub(crate) const OID_AT_L: &[u8] = &[0x55, 0x04, 0x07];
pub(crate) const OID_AT_ST: &[u8] = &[0x55, 0x04, 0x08];
pub(crate) const OID_AT_O: &[u8] = &[0x55, 0x04, 0x0A];
pub(crate) const OID_AT_OU: &[u8] = &[0x55, 0x04, 0x0B];
pub(crate) const OID_AT_SERIAL: &[u8] = &[0x55, 0x04, 0x05];

fn dn_type_from_oid(oid: &[u8]) -> (DN_Attribute_Type, bool) {
    if oid == OID_AT_CN {
        return (DN_Attribute_Type::Common_Name, true);
    }
    if oid == OID_AT_C {
        return (DN_Attribute_Type::Country, true);
    }
    if oid == OID_AT_L {
        return (DN_Attribute_Type::Locality, true);
    }
    if oid == OID_AT_ST {
        return (DN_Attribute_Type::State_Or_Province, true);
    }
    if oid == OID_AT_O {
        return (DN_Attribute_Type::Organization, true);
    }
    if oid == OID_AT_OU {
        return (DN_Attribute_Type::Organizational_Unit, true);
    }
    if oid == OID_AT_SERIAL {
        return (DN_Attribute_Type::Serial_Number, true);
    }
    return (DN_Attribute_Type::Other, false);
}

/// parse_dn decodes a DER Name (RDNSequence) into its attributes.
pub fn parse_dn(der: &[u8]) -> Result<Vec<DN_Attribute>, Error> {
    let mut cur = asn1::Cursor { data: der, pos: 0 };
    let mut seq = match asn1::read_sequence(&mut cur) {
        Ok(v) => v,
        Err(_) => return Err(Error::Malformed),
    };
    if asn1::done(&cur) != asn1::Error::None {
        return Err(Error::Malformed);
    }
    let mut count = 0usize;
    {
        let mut tmp = seq;
        while !asn1::is_empty(&tmp) {
            let mut rdn = match asn1::read_set(&mut tmp) {
                Ok(v) => v,
                Err(_) => return Err(Error::Malformed),
            };
            while !asn1::is_empty(&rdn) {
                match asn1::read_sequence(&mut rdn) {
                    Ok(_) => {}
                    Err(_) => return Err(Error::Malformed),
                }
                count += 1;
            }
        }
    }
    if count == 0 {
        return Ok(Vec::new());
    }
    let mut out: Vec<DN_Attribute> = Vec::with_capacity(count);
    while !asn1::is_empty(&seq) {
        let mut rdn = match asn1::read_set(&mut seq) {
            Ok(v) => v,
            Err(_) => return Err(Error::Malformed),
        };
        while !asn1::is_empty(&rdn) {
            let mut atv = match asn1::read_sequence(&mut rdn) {
                Ok(v) => v,
                Err(_) => return Err(Error::Malformed),
            };
            let oid = match asn1::read_oid(&mut atv) {
                Ok(v) => v,
                Err(_) => return Err(Error::Malformed),
            };
            let any = match asn1::read_any(&mut atv) {
                Ok(v) => v,
                Err(_) => return Err(Error::Malformed),
            };
            if asn1::done(&atv) != asn1::Error::None {
                return Err(Error::Malformed);
            }
            let tp = dn_type_from_oid(oid);
            let val = String::from_utf8_lossy(any.1).into_owned();
            let mut attr = DN_Attribute {
                r#type: tp.0,
                value: val,
                oid: Vec::new(),
            };
            if !tp.1 {
                attr.oid = oid.to_vec();
            }
            out.push(attr);
        }
    }
    return Ok(out);
}

/// dn_get returns the value of the first attribute of `r#type`, and whether one was present.
pub fn dn_get(attrs: &[DN_Attribute], r#type: DN_Attribute_Type) -> (String, bool) {
    let mut i = 0usize;
    while i < attrs.len() {
        if attrs[i].r#type == r#type {
            return (attrs[i].value.clone(), true);
        }
        i += 1;
    }
    return (String::new(), false);
}

fn dn_escape(out: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = bytes[i];
        let lead = i == 0 && (c == b' ' || c == b'#');
        let trail = i + 1 == bytes.len() && c == b' ';
        match c {
            b'"' | b'+' | b',' | b';' | b'<' | b'>' | b'\\' | 0x00 => {
                out.push(b'\\');
                out.push(c);
            }
            _ => {
                if lead || trail {
                    out.push(b'\\');
                }
                out.push(c);
            }
        }
        i += 1;
    }
    return;
}

/// dn_string renders attributes as an RFC 4514 string, RDNs in reverse order.
pub fn dn_string(attrs: &[DN_Attribute]) -> String {
    let mut out: Vec<u8> = Vec::new();
    let mut i = attrs.len();
    while i > 0 {
        i -= 1;
        let a = &attrs[i];
        if i != attrs.len() - 1 {
            out.push(b',');
        }
        match a.r#type {
            DN_Attribute_Type::Common_Name => out.extend_from_slice(b"CN"),
            DN_Attribute_Type::Country => out.push(b'C'),
            DN_Attribute_Type::Locality => out.push(b'L'),
            DN_Attribute_Type::State_Or_Province => out.extend_from_slice(b"ST"),
            DN_Attribute_Type::Organization => out.push(b'O'),
            DN_Attribute_Type::Organizational_Unit => out.extend_from_slice(b"OU"),
            DN_Attribute_Type::Serial_Number => out.extend_from_slice(b"serialNumber"),
            DN_Attribute_Type::Other => {
                let s_opt = asn1::oid_to_string(&a.oid);
                match s_opt {
                    Ok(s) => out.extend_from_slice(s.as_bytes()),
                    Err(_) => out.push(b'?'),
                }
            }
        }
        out.push(b'=');
        dn_escape(&mut out, &a.value);
    }
    match String::from_utf8(out) {
        Ok(v) => return v,
        Err(_) => return String::new(),
    }
}

/// serial_string formats the certificate serial as upper-case colon-separated hex.
pub fn serial_string(cert: &Certificate) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::new();
    let mut i = 0usize;
    while i < cert.serial.len() {
        if i != 0 {
            out.push(':');
        }
        let octet = cert.serial[i];
        out.push(HEX[(octet >> 4) as usize] as char);
        out.push(HEX[(octet & 0x0F) as usize] as char);
        i += 1;
    }
    return out;
}
