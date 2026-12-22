use super::*;

#[test]
fn compression_jump_count_and_answer_count_are_independent() {
    let mut bytes = reply(1);
    let mut previous = 12u16;
    for jumps in 1..=17 {
        let start = bytes.len() as u16;
        record(&mut bytes, &(0xc000 | previous).to_be_bytes(), 1, V4);
        previous = start;
        if jumps >= 15 {
            assert_eq!(pin(&bytes, &reply(28)).is_ok(), jumps <= 16);
        }
    }
    let mut bytes = reply(1);
    for count in 1..=65 {
        record(&mut bytes, OWNER, 1, V4);
        if count >= 63 {
            assert_eq!(pin(&bytes, &reply(28)).is_ok(), count <= 64);
        }
    }
}

fn chain(kind: u16, data: &[u8], count: u8) -> Vec<u8> {
    let mut bytes = reply(kind);
    let mut owner = OWNER.to_vec();
    for i in 0..count {
        let target = [1, b'a' + i, 0xc0, 16];
        record(&mut bytes, &owner, 5, &target);
        owner = target.to_vec();
    }
    record(&mut bytes, &owner, kind, data);
    bytes
}

#[test]
fn bound_the_entire_alias_chain() {
    for count in 7..=9 {
        let result = pin(&chain(1, V4, count), &chain(28, V6, count));
        assert_eq!(result.is_ok(), count <= 8);
    }
}

fn long_name(first: usize, last: usize) -> Vec<u8> {
    let mut name = Vec::new();
    for len in [first, 63, 63, last] {
        name.push(len as u8);
        name.extend(std::iter::repeat_n(b'a', len));
    }
    name.push(0);
    name
}

fn long_reply(kind: u16, data: &[u8], name: &[u8]) -> Vec<u8> {
    let mut bytes = reply(kind);
    record(&mut bytes, OWNER, 5, name);
    record(&mut bytes, &[0xc0, 45], kind, data);
    bytes
}

#[test]
fn bound_labels_and_expansion_including_pointer_suffix_and_root() {
    for first in 62..=64 {
        let name = long_name(first, 50);
        let result = pin(&long_reply(1, V4, &name), &long_reply(28, V6, &name));
        assert_eq!(result.is_ok(), first <= 63);
    }
    for size in 254..=256 {
        let mut name = long_name(63, size - 194);
        assert_eq!(name.len(), size);
        for compressed in [false, true] {
            if compressed {
                // Replace the last five wire bytes with the compressed "org.".
                name[192] -= 4;
                name.truncate(size - 5);
                name.extend([0xc0, 24]);
            }
            let result = pin(&long_reply(1, V4, &name), &long_reply(28, V6, &name));
            assert_eq!(result.is_ok(), size <= 255);
        }
    }
}

#[test]
fn bound_complete_message_bytes_before_parsing() {
    for size in 4095..=4097 {
        let name = long_name(63, 45);
        // Only the intermediate label varies. The rest occupies 4,094 bytes.
        let middle = vec![b'b'; size - 4094];
        let mut alias = vec![middle.len() as u8];
        alias.extend(middle);
        alias.extend([0xc0, 16]);
        let mut a = reply(1);
        let mut aaaa = reply(28);
        for bytes in [&mut a, &mut aaaa] {
            record(bytes, OWNER, 5, &alias);
            record(bytes, &[0xc0, 45], 5, &name);
        }
        for _ in 0..15 {
            record(&mut a, &name, 1, V4);
        }
        record(&mut aaaa, &name, 28, V6);
        assert_eq!(a.len(), size);
        assert_eq!(pin(&a, &aaaa).is_ok(), size <= 4096);
    }
}
