//! The address lookup table account stores a fixed 56-byte header, then the
//! addresses. The `authority` field always takes 33 bytes in that header
//! (a one-byte tag plus 32 bytes), whether or not it is set. These tests check
//! the generated client against bytes written by the program itself.

use {
    solana_address::Address,
    solana_address_lookup_table_client::accounts::AddressLookupTable as ClientTable,
    solana_address_lookup_table_program::state::{
        AddressLookupTable as ProgramTable, LookupTableMeta, LOOKUP_TABLE_META_SIZE,
    },
    solana_pubkey::Pubkey,
    std::borrow::Cow,
};

fn program_bytes(authority: Option<Pubkey>, addresses: &[Pubkey]) -> Vec<u8> {
    let meta = LookupTableMeta {
        deactivation_slot: 42,
        last_extended_slot: 7,
        last_extended_slot_start_index: 3,
        authority,
        _padding: 0,
    };
    ProgramTable {
        meta,
        addresses: Cow::Owned(addresses.to_vec()),
    }
    .serialize_for_tests()
    .unwrap()
}

fn to_address(pubkey: &Pubkey) -> Address {
    Address::new_from_array(pubkey.to_bytes())
}

fn check(authority: Option<Pubkey>) {
    let addresses = [Pubkey::new_unique(), Pubkey::new_unique()];
    let data = program_bytes(authority, &addresses);
    assert_eq!(data.len(), LOOKUP_TABLE_META_SIZE + 2 * 32);

    let table = ClientTable::from_bytes(&data).unwrap();
    assert_eq!(table.discriminator, 1);
    assert_eq!(table.deactivation_slot, 42);
    assert_eq!(table.last_extended_slot, 7);
    assert_eq!(table.last_extended_slot_start_index, 3);
    assert_eq!(
        table.authority.map(|a| a.to_bytes()),
        authority.map(|a| a.to_bytes())
    );
    let decoded: Vec<Address> = table.addresses.iter().copied().collect();
    let expected: Vec<Address> = addresses.iter().map(to_address).collect();
    assert_eq!(decoded, expected);

    // Writing the decoded account back gives the program's bytes.
    assert_eq!(borsh::to_vec(&table).unwrap(), data);
}

#[test]
fn decode_table_with_authority() {
    check(Some(Pubkey::new_unique()));
}

#[test]
fn decode_frozen_table() {
    check(None);
}
