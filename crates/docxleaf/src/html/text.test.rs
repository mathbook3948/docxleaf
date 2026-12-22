use super::*;
use crate::fixture::cases;

cases! {
    decode;
    byte_order_marks_choose_the_encoding:
        b"\xef\xbb\xbfcaf\xc3\xa9"
        => "café",
        b"\xff\xfeh\x00i\x00"
        => "hi",
        b"\xfe\xff\x00h\x00i"
        => "hi";
    bytes_that_are_not_utf8_read_as_windows_1252: b"caf\xe9 \x93q\x94" => "café \u{201c}q\u{201d}";
    characters_outside_a_document_are_dropped: b"a\x01b\x0ec" => "abc";
}

cases! {
    first_html_part;
    a_plain_html_message_is_its_own_part: b"Content-Type: text/html\r\n\r\n<p>x</p>" => Some(b"<p>x</p>".to_vec());
    folded_headers_and_quoted_boundaries_are_read:
        concat!(
            "Content-Type: multipart/related;\r\n",
            "\tboundary=\"----=_x\"\r\n\r\n",
            "preamble\r\n",
            "------=_x\r\n",
            "Content-Type: image/png\r\n\r\n",
            "png\r\n",
            "------=_x\r\n",
            "Content-Type: TEXT/HTML\r\n\r\n",
            "<p>found</p>\r\n",
            "------=_x--\r\n",
        ).as_bytes()
        => Some(b"<p>found</p>".to_vec());
    a_message_without_html_has_no_part: b"Content-Type: text/plain\r\n\r\nhi" => None;
}

cases! {
    quoted_printable;
    quoted_printable_keeps_bad_escapes: b"a=3Db=\r\nc=ZZ=" => b"a=bc=ZZ=".to_vec();
}

cases! {
    base64;
    base64_skips_whitespace_and_stops_at_padding: b"aGVs\r\nbG8=\r\n" => b"hello".to_vec();
}
