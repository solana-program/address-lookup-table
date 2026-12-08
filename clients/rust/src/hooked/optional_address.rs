use {
    borsh::{
        io::{Error, ErrorKind, Read, Result, Write},
        BorshDeserialize, BorshSerialize,
    },
    core::ops::Deref,
    solana_address::Address,
};

/// An optional address that always takes 33 bytes: a one-byte tag, then the
/// 32 address bytes, which are zero when there is no address.
///
/// This is how the program lays out the lookup table's `authority`, so that
/// the addresses always start at the same offset. The `borsh` encoding of an
/// `Option<Address>` takes a single byte for `None`, which would shift every
/// field after it.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct OptionalAddress(pub Option<Address>);

impl OptionalAddress {
    /// The number of bytes the field takes in account data.
    pub const LEN: usize = 1 + 32;
}

impl Deref for OptionalAddress {
    type Target = Option<Address>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<Option<Address>> for OptionalAddress {
    fn from(value: Option<Address>) -> Self {
        Self(value)
    }
}

impl From<OptionalAddress> for Option<Address> {
    fn from(value: OptionalAddress) -> Self {
        value.0
    }
}

impl BorshSerialize for OptionalAddress {
    fn serialize<W: Write>(&self, writer: &mut W) -> Result<()> {
        match &self.0 {
            Some(address) => {
                writer.write_all(&[1])?;
                writer.write_all(address.as_ref())
            }
            None => writer.write_all(&[0; Self::LEN]),
        }
    }
}

impl BorshDeserialize for OptionalAddress {
    fn deserialize_reader<R: Read>(reader: &mut R) -> Result<Self> {
        let mut bytes = [0u8; Self::LEN];
        reader.read_exact(&mut bytes)?;
        let (tag, address) = bytes.split_at(1);
        match tag[0] {
            0 => Ok(Self(None)),
            1 => {
                let address: [u8; 32] = address
                    .try_into()
                    .map_err(|_| Error::new(ErrorKind::InvalidData, "address is not 32 bytes"))?;
                Ok(Self(Some(Address::new_from_array(address))))
            }
            tag => Err(Error::new(
                ErrorKind::InvalidData,
                format!("invalid option tag {tag}"),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn none_takes_33_zero_bytes() {
        let bytes = borsh::to_vec(&OptionalAddress(None)).unwrap();
        assert_eq!(bytes, [0u8; OptionalAddress::LEN]);
        assert_eq!(
            OptionalAddress::try_from_slice(&bytes).unwrap(),
            OptionalAddress(None)
        );
    }

    #[test]
    fn some_round_trips() {
        let address = Address::new_from_array([7; 32]);
        let bytes = borsh::to_vec(&OptionalAddress(Some(address))).unwrap();
        assert_eq!(bytes.len(), OptionalAddress::LEN);
        assert_eq!(bytes[0], 1);
        assert_eq!(&bytes[1..], address.as_ref());
        assert_eq!(
            OptionalAddress::try_from_slice(&bytes).unwrap(),
            OptionalAddress(Some(address))
        );
    }

    #[test]
    fn rejects_bad_tag_and_short_input() {
        let mut bytes = [0u8; OptionalAddress::LEN];
        bytes[0] = 2;
        assert!(OptionalAddress::try_from_slice(&bytes).is_err());
        assert!(OptionalAddress::try_from_slice(&[0u8; 1]).is_err());
    }
}
