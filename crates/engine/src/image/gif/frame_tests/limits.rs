use super::*;

#[test]
fn counts_frames_even_when_the_requested_frame_is_first() {
    for count in [255, 256, 257] {
        let bytes = [HEADER, &GREEN.repeat(count), b";"].concat();
        if count <= 256 {
            expect(
                &bytes,
                Index(count - 1),
                [G, CLEAR, CLEAR, CLEAR, CLEAR, CLEAR],
            );
        } else {
            assert_eq!(gif_frame(&bytes, Index(0)).err(), Some(Limit("GIF frames")));
        }
    }
}

#[test]
fn charges_all_rectangles_before_the_first_invalid_stream_can_expand() {
    let mut header = HEADER.to_vec();
    header[6..10].copy_from_slice(&[0xa0, 0x0f, 0xa0, 0x0f]);
    // 4000 by 3999 plus the last row, one index either side. Invalid
    // codes make expansion distinguishable from a header-only refusal.
    let mut large = GREEN.to_vec();
    large[5..9].copy_from_slice(&[0xa0, 0x0f, 0x9f, 0x0f]);
    large[12] = 0xff;
    for count in [3999u16, 4000, 4001] {
        let mut last = GREEN.to_vec();
        last[5..7].copy_from_slice(&(count - 1).to_le_bytes());
        let bytes = [&header[..], &large, &last, GREEN, b";"].concat();
        let error = if count > 4000 {
            Limit("GIF indices")
        } else {
            Malformed
        };
        assert_eq!(gif_frame(&bytes, Index(0)).err(), Some(error));
    }
}

#[test]
fn encoded_limit_is_inclusive_and_precedes_parsing() {
    let bytes = vec![0; (8 << 20) + 1];
    for end in [bytes.len() - 2, bytes.len() - 1] {
        assert_eq!(gif_frame(&bytes[..end], Index(0)).err(), Some(Malformed));
    }
    assert_eq!(
        gif_frame(&bytes, Index(0)).err(),
        Some(Limit("encoded bytes"))
    );
}

// Clear the 9-bit dictionary on each row. Runs of length 1 through
// 125 give 7875 red indices. One more reference completes the row.
// Fixed code widths avoid relying on the decoder to pack these files.
fn red_rows(rows: u16, last_run: u16) -> Vec<u8> {
    let mut frame = GREEN[..9].to_vec();
    let columns = 7875 + last_run;
    frame[5..7].copy_from_slice(&columns.to_le_bytes());
    frame[7..9].copy_from_slice(&rows.to_le_bytes());
    frame.extend([0, 8]);
    let mut data = Vec::new();
    let mut pending = 0u16;
    let mut bits = 0;
    let mut pack = |code: u16| {
        pending |= code << bits;
        bits += 9;
        while bits >= 8 {
            data.push(pending as u8);
            pending >>= 8;
            bits -= 8;
        }
    };
    for _ in 0..rows {
        pack(256);
        pack(0);
        for code in 258..=381 {
            pack(code);
        }
        pack(256 + last_run);
    }
    pack(257);
    if bits > 0 {
        data.push(pending as u8);
    }
    for block in data.chunks(255) {
        frame.push(block.len() as u8);
        frame.extend(block);
    }
    frame.push(0);
    frame
}

#[test]
fn valid_streams_reach_the_cumulative_limit_one_index_at_a_time() {
    let mut header = HEADER.to_vec();
    header[6..10].copy_from_slice(&[0x40, 0x1f, 0xd0, 0x07]);
    let mut bytes = [header, red_rows(1999, 125), red_rows(1, 124)].concat();
    bytes.push(b';');
    for count in 0..=1 {
        let image = gif_frame(&bytes, Index(count + 1)).unwrap().unwrap();
        let pixels = image.rgba.as_chunks::<4>().0;
        assert_eq!(pixels.len(), 16_000_000);
        assert_eq!(pixels[0], if count == 0 { R } else { G });
        assert!(pixels[1..15_992_000].iter().all(|&pixel| pixel == R));
        assert!(pixels[15_992_000..].iter().all(|&pixel| pixel == CLEAR));
        bytes.pop();
        bytes.extend(GREEN);
        bytes.push(b';');
    }
    assert_eq!(
        gif_frame(&bytes, Index(3)).err(),
        Some(Limit("GIF indices"))
    );
}
