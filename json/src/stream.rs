//! UTF-8 stream reader.
//!
//! [`RuneSource`] turns any [`io::Read`] into a stream of [`utf8::Rune`]s:
//!
//! * broken UTF-8 sequences are detected byte by byte and can either abort
//!   the parse ([`utf8::Rune::Bad`]) or be replaced by the Unicode
//!   replacement character (see [`RuneSource::set_replacement`]);
//! * the bytes of a broken sequence after its lead byte are pushed back, so
//!   that the following runes stay in sync with the stream;
//! * line and column counters are maintained while reading: `lineno` counts
//!   the newline runes consumed so far and `colno` the runes consumed since
//!   the last newline.

/* Copyright (C) 2019-2021 Daniil Stepanov.
 *
 * This file is part of Tinyjson.
 *
 * Use of this source code is governed by the MIT
 * license that can be found in the LICENSE file.
 */

use std::io;

use crate::utf8::{self, Rune};

/// Size of the internal byte buffer used to read from the underlying reader.
const READBUF: usize = 8192;

/// How many lookahead bytes can be kept to synchronize an invalid UTF-8
/// sequence. A broken 4-byte sequence pushes back at most 3 bytes.
const LABYTES: usize = 10;

/// UTF-8 stream reader over an [`io::Read`].
pub struct RuneSource<R: io::Read> {
    inner: R,
    buf: Vec<u8>,
    bufpos: usize,
    buflen: usize,

    /// Lookahead bytes to synchronize an invalid UTF-8 sequence.
    labytes: [u8; LABYTES],
    lenlabytes: usize,

    /// The single rune that was pushed back, if any.
    peekrune: Rune,

    /// Use replacement characters for bad runes?
    replacement: bool,

    /// Line counter: number of newline runes consumed so far.
    lineno: u64,
    /// Column counter: number of runes consumed since the last newline.
    colno: u64,
}

impl<R: io::Read> RuneSource<R> {
    /// Wrap `inner` into a rune source.
    pub fn new(inner: R) -> Self {
        RuneSource {
            inner,
            buf: vec![0; READBUF],
            bufpos: 0,
            buflen: 0,
            labytes: [0; LABYTES],
            lenlabytes: 0,
            peekrune: Rune::Eof,
            replacement: false,
            lineno: 0,
            colno: 0,
        }
    }

    /// If set, broken UTF-8 sequences decode to the Unicode replacement
    /// character (and the broken bytes after the lead byte are replayed);
    /// otherwise a broken sequence yields [`utf8::Rune::Bad`].
    pub fn set_replacement(&mut self, replacement: bool) {
        self.replacement = replacement;
    }

    /// Current line counter (number of newline runes consumed so far).
    pub fn lineno(&self) -> u64 {
        self.lineno
    }

    /// Current column counter (runes consumed since the last newline).
    pub fn colno(&self) -> u64 {
        self.colno
    }

    /// Take the underlying reader back.
    pub fn into_inner(self) -> R {
        self.inner
    }

    /// Read one byte, `None` on end of input. I/O errors act as end of input.
    fn getbyte(&mut self) -> Option<u8> {
        if self.bufpos < self.buflen {
            let b = self.buf[self.bufpos];
            self.bufpos += 1;
            return Some(b);
        }

        loop {
            match self.inner.read(&mut self.buf) {
                Ok(0) => return None,
                Ok(n) => {
                    self.buflen = n;
                    self.bufpos = 1;
                    return Some(self.buf[0]);
                }
                Err(ref e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => return None,
            }
        }
    }

    /// Read the next rune from the stream, decoding UTF-8 byte by byte.
    ///
    /// Returns [`utf8::Rune::Eof`] on end of input. A broken sequence is
    /// synchronized: its lead byte is consumed and the trailing bytes are
    /// pushed back into the lookahead buffer, so the next read resumes with
    /// them.
    fn read_rune(&mut self) -> Rune {
        let c: u8;
        if self.lenlabytes != 0 {
            // Do we have lookahead bytes?
            self.lenlabytes -= 1;
            c = self.labytes[self.lenlabytes];
        } else {
            match self.getbyte() {
                None => return Rune::Eof,
                Some(b) => c = b,
            }
        }

        let clen = utf8::len1(c);
        let mut chbuf = [0u8; 4];
        let mut lenchbuf;

        if clen == 0 {
            // invalid header: only the lead byte is consumed
            return self.invalid_rune(&[]);
        }
        if clen == 1 {
            // ascii
            return Rune::Ch(c as char);
        }

        chbuf[0] = c;
        lenchbuf = 1;

        // Read the continuation octets. The sequence is broken when a byte
        // is not a continuation or when the input ends.
        //
        // NOTE: the lookahead buffer never supplies these bytes. It only
        // ever receives the trailing bytes of one broken sequence, that is
        // continuation bytes plus optionally one last non-continuation
        // byte, and the bytes are consumed one [`RuneSource::read_rune`]
        // call at a time. By the time a multi-byte lead byte opens a new
        // sequence, every continuation byte has been reported already and
        // the buffer is empty again, so the octets here always come from
        // the stream. The assertion keeps that invariant loud.
        let mut broken = false;
        for _ in 0..(clen - 1) {
            debug_assert_eq!(self.lenlabytes, 0);
            if let Some(b) = self.getbyte() {
                chbuf[lenchbuf] = b;
                lenchbuf += 1;
                if (b & 0xc0) == 0x80 {
                    // continuation octet?
                    continue;
                }
            } // else: eof inside the sequence
            broken = true;
            break;
        }

        if !broken {
            if let Some(rune) = utf8::decode_rune(&chbuf[..clen], clen) {
                return Rune::Ch(rune);
            }
        }

        // The sequence is invalid (or truncated by end of input).
        self.invalid_rune(&chbuf[..lenchbuf])
    }

    /// Handle an invalid sequence: return the trailing bytes to the
    /// lookahead buffer and report a replacement rune or a bad rune.
    ///
    /// `chbuf` holds the bytes read for the broken sequence including its
    /// lead byte (which is dropped, not returned).
    fn invalid_rune(&mut self, chbuf: &[u8]) -> Rune {
        if self.replacement {
            debug_assert!(self.lenlabytes + chbuf.len() <= LABYTES);
            // return invalid trailing bytes; keep their read order so that
            // the stream stays in sync. The lead byte (index 0) is dropped.
            let trailing: &[u8] = if chbuf.len() > 1 { &chbuf[1..] } else { &[] };
            for &b in trailing.iter().rev() {
                self.labytes[self.lenlabytes] = b;
                self.lenlabytes += 1;
            }
            return Rune::Ch(utf8::REPLACEMENT_RUNE);
        }

        Rune::Bad
    }

    /// Read the next rune: either a fresh one from the stream or the rune
    /// pushed back by [`RuneSource::ungetrune`].
    ///
    /// Returns the rune and whether it was freshly read from the stream.
    fn getrune_aux(&mut self) -> (Rune, bool) {
        if self.peekrune == Rune::Eof {
            // no lookahead rune read: read it from the stream
            (self.read_rune(), true)
        } else {
            let rune = self.peekrune; // get lookahead as just read rune
            self.peekrune = Rune::Eof; // now lookahead rune is wasted
            (rune, false)
        }
    }

    fn newline(&mut self) {
        self.lineno += 1;
        self.colno = 0;
    }

    /// Read the next rune, keeping the line/column counters up to date.
    ///
    /// Line breaks are normalized: LF, CRLF and standalone CR as well as the
    /// other Unicode newlines all yield `\n` and bump the line counter. A
    /// freshly read broken UTF-8 sequence yields [`utf8::Rune::Bad`] (unless
    /// replacement is enabled).
    pub fn getrune(&mut self) -> Rune {
        let (c, fresh) = self.getrune_aux();
        if c == Rune::Bad && fresh {
            // a freshly read broken rune: let the caller report it
            return Rune::Bad;
        }

        if c == Rune::Ch('\n') {
            self.newline();
            return c;
        }

        if c == Rune::Ch('\r') {
            let (c2, _fresh2) = self.getrune_aux();
            match c2 {
                Rune::Bad => return Rune::Bad,
                Rune::Ch('\n') => {
                    // CRLF: the line feed is part of the line break
                    self.newline();
                    return Rune::Ch('\n');
                }
                // just \r: give the read rune back (canceling end of input
                // is ignored) and count this break only
                _ => {
                    self.ungetrune(c2);
                    self.newline();
                    return Rune::Ch('\n');
                }
            }
        }

        if let Rune::Ch(ch) = c {
            if utf8::rune_isnewline(ch) {
                self.newline();
                return Rune::Ch('\n');
            }
        }

        self.colno += 1;

        c // not newline
    }

    /// Cancel the rune read by [`RuneSource::getrune`].
    ///
    /// End of input is ignored. There is a single pushback slot: canceling
    /// again replaces the canceled rune without waiting for it to be read.
    pub fn ungetrune(&mut self, rune: Rune) {
        if rune == Rune::Eof {
            return; // ignore canceling EOF
        }
        self.peekrune = rune;
    }
}
