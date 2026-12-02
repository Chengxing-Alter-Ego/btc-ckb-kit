use btc_tx::{ParseError, StrippedTransaction};

const GENESIS: &str = include_str!("../../../vectors/genesis.hex");
const MULTI_INPUT: &str = include_str!("../../../vectors/481824-10.hex");
const SEGWIT_STRIPPED: &str = include_str!("../../../vectors/481824-12.stripped.hex");
const SEGWIT_FULL: &str = include_str!("../../../vectors/481824-12.witness.hex");

fn bytes(fixture: &str) -> Vec<u8> {
    hex::decode(fixture.trim()).unwrap()
}

#[test]
fn section_4_2_rule_2_txids_match_three_mined_transactions() {
    for (fixture, displayed_txid) in [
        (
            GENESIS,
            "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b",
        ),
        (
            MULTI_INPUT,
            "3ce0530d0ff1ae9ed5eeb1cbf6b8fcdb0031de84c9efaaf83b3b365ef5466eb7",
        ),
        (
            SEGWIT_STRIPPED,
            "8f907925d2ebe48765103e6845c06f1f2bb77c6adc1cc002865865eb5cfd5c1c",
        ),
    ] {
        let raw = bytes(fixture);
        let mut txid = StrippedTransaction::parse(&raw).unwrap().txid();
        txid.reverse();
        assert_eq!(hex::encode(txid), displayed_txid);
    }
}

#[test]
fn section_4_2_rule_2_rejects_the_witness_serialization_of_the_same_spend() {
    let raw = bytes(SEGWIT_FULL);
    assert_eq!(
        StrippedTransaction::parse(&raw).unwrap_err(),
        ParseError::MissingInputs
    );
}

fn single_input_prefix() -> Vec<u8> {
    let mut tx = 1_i32.to_le_bytes().to_vec();
    tx.push(1);
    tx.extend([0x11; 32]);
    tx.extend(0_u32.to_le_bytes());
    tx.push(0); // Empty scriptSig.
    tx.extend(u32::MAX.to_le_bytes());
    tx
}

fn with_output_script(length_prefix: &[u8], script_len: usize) -> Vec<u8> {
    let mut tx = single_input_prefix();
    tx.push(1);
    tx.extend(1_u64.to_le_bytes());
    tx.extend(length_prefix);
    tx.resize(tx.len() + script_len, 0x51);
    tx.extend(0_u32.to_le_bytes());
    tx
}

#[test]
fn section_4_2_rule_3_checks_the_exact_64_byte_boundary() {
    for length in [3, 4, 5] {
        let tx = with_output_script(&[length], usize::from(length));
        assert_eq!(tx.len(), 60 + usize::from(length));
        let parsed = StrippedTransaction::parse(&tx);
        if tx.len() == 64 {
            assert_eq!(parsed.unwrap_err(), ParseError::MerkleNodeLength);
        } else {
            parsed.unwrap();
        }
    }
}

#[test]
fn section_4_2_rule_2_rejects_every_truncated_prefix_of_the_vectors() {
    for fixture in [GENESIS, MULTI_INPUT, SEGWIT_STRIPPED] {
        let raw = bytes(fixture);
        for end in 0..raw.len() {
            assert!(
                StrippedTransaction::parse(&raw[..end]).is_err(),
                "accepted {end} bytes"
            );
        }
    }
}

#[test]
fn section_4_2_rule_2_requires_the_end_of_the_transaction() {
    let mut raw = bytes(GENESIS);
    raw.push(0);
    assert_eq!(
        StrippedTransaction::parse(&raw).unwrap_err(),
        ParseError::TrailingBytes
    );
}

#[test]
fn section_4_2_rule_2_requires_inputs_and_outputs() {
    let no_inputs = [1, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(
        StrippedTransaction::parse(&no_inputs).unwrap_err(),
        ParseError::MissingInputs
    );

    let mut no_outputs = single_input_prefix();
    no_outputs.push(0);
    no_outputs.extend(0_u32.to_le_bytes());
    assert_eq!(
        StrippedTransaction::parse(&no_outputs).unwrap_err(),
        ParseError::MissingOutputs
    );
}

#[test]
fn section_4_2_rule_2_requires_minimal_compact_size_encodings() {
    for prefix in [
        &[0xfd, 7, 0][..],
        &[0xfe, 7, 0, 0, 0],
        &[0xff, 7, 0, 0, 0, 0, 0, 0, 0],
        &[0xfd, 0xfc, 0],
        &[0xfe, 0xff, 0xff, 0, 0],
        &[0xff, 0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0],
    ] {
        let tx = with_output_script(prefix, 7);
        assert_eq!(
            StrippedTransaction::parse(&tx).unwrap_err(),
            ParseError::NonMinimalCompactSize
        );
    }
}

#[test]
fn section_4_2_rule_2_reads_canonical_multibyte_script_lengths() {
    for (prefix, length) in [
        (&[0xfc][..], 252),
        (&[0xfd, 0xfd, 0x00], 253),
        (&[0xfd, 0xff, 0xff], 65_535),
        (&[0xfe, 0x00, 0x00, 0x01, 0x00], 65_536),
    ] {
        StrippedTransaction::parse(&with_output_script(prefix, length)).unwrap();
    }
}

#[test]
fn section_4_2_rule_2_rejects_counts_and_lengths_larger_than_the_buffer() {
    let huge = [0xff; 9];
    let mut count = 1_i32.to_le_bytes().to_vec();
    count.extend(huge);
    assert_eq!(
        StrippedTransaction::parse(&count).unwrap_err(),
        ParseError::Truncated
    );
    let script = with_output_script(&huge, 0);
    assert_eq!(
        StrippedTransaction::parse(&script).unwrap_err(),
        ParseError::Truncated
    );
}
