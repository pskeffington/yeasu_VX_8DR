//! Offline validation for VX-8DR raw clone images. No device access.
pub const SIZE: usize = 65227;
pub const HEADER: usize = 10;
pub const MODEL: &[u8; 5] = b"AH29D";
const RANGES: [(usize, usize); 5] = [(0x64a,0x6c8),(0x6ca,0x748),(0x74a,0x7c8),(0x7ca,0x848),(0,0xfec9)];
#[derive(Debug, PartialEq, Eq)]
pub enum Error { Length, Model, Checksum(usize), Bcd, Channel, Overflow, State }
pub fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |a, &b| a.wrapping_add(b))
}
pub fn validate(bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() != SIZE { return Err(Error::Length); }
    if !bytes.starts_with(MODEL) { return Err(Error::Model); }
    for (a,b) in RANGES {
        if checksum(&bytes[a..=b]) != bytes[b+1] { return Err(Error::Checksum(b+1)); }
    }
    Ok(())
}
pub fn bcd_khz(bytes: [u8;3]) -> Result<u32, Error> {
    let mut n = 0u32;
    for b in bytes {
        for d in [b >> 4, b & 15] {
            if d > 9 { return Err(Error::Bcd); }
            n = n * 10 + u32::from(d);
        }
    }
    Ok(n)
}
/// Raw stored frequency in Hz, not fractional-step corrected.
pub fn stored_hz(bytes: [u8;3]) -> Result<u32, Error> { Ok(bcd_khz(bytes)? * 1000) }
pub fn record_offset(channel: usize) -> Result<usize, Error> {
    if !(1..=900).contains(&channel) { return Err(Error::Channel); }
    Ok(0x328a + 32*(channel-1))
}
#[derive(Debug, PartialEq, Eq)]
pub enum State { Header, AckPending, Body, Complete, Failed }
/// Mock-only incremental receiver. ACK is returned as an event, never sent to a port.
/// Echo handling is deliberately deferred; payload bytes are never stripped.
pub struct Receiver { bytes: Vec<u8>, state: State }
impl Default for Receiver { fn default() -> Self { Self::new() } }
impl Receiver {
    pub fn new() -> Self { Self { bytes: Vec::with_capacity(SIZE), state: State::Header } }
    pub fn state(&self) -> &State { &self.state }
    fn fail<T>(&mut self, error: Error) -> Result<T, Error> { self.state = State::Failed; Err(error) }
    pub fn feed(&mut self, bytes: &[u8]) -> Result<(), Error> {
        let limit = match self.state { State::Header => HEADER, State::Body => SIZE, _ => return self.fail(Error::State) };
        if bytes.len() > limit-self.bytes.len() { return self.fail(Error::Overflow); }
        self.bytes.extend_from_slice(bytes);
        if self.state == State::Header && self.bytes.len() == HEADER {
            if !self.bytes.starts_with(MODEL) { return self.fail(Error::Model); }
            self.state = State::AckPending;
        } else if self.state == State::Body && self.bytes.len() == SIZE {
            if let Err(e) = validate(&self.bytes) { return self.fail(e); }
            self.state = State::Complete;
        }
        Ok(())
    }
    pub fn acknowledge(&mut self) -> Result<u8, Error> {
        if self.state != State::AckPending { return self.fail(Error::State); }
        self.state = State::Body;
        Ok(0x06)
    }
    pub fn abort(&mut self) { self.state = State::Failed; }
    pub fn image(&self) -> Result<&[u8], Error> {
        if self.state != State::Complete { return Err(Error::State); }
        Ok(&self.bytes)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Vec<u8> {
        let mut b = vec![0u8;SIZE];
        b[..5].copy_from_slice(MODEL);
        b[10] = 6;
        for (a,z) in RANGES { b[z+1] = checksum(&b[a..=z]); }
        b
    }
    #[test] fn additive_wrap() { assert_eq!(checksum(&[255,2]),1); }
    #[test] fn valid_fixture() { assert_eq!(validate(&fixture()),Ok(())); }
    #[test] fn wrong_size() { assert_eq!(validate(&[0;10]),Err(Error::Length)); }
    #[test] fn wrong_model() { let mut b=fixture(); b[0]=0; assert_eq!(validate(&b),Err(Error::Model)); }
    #[test] fn corrupt_global() { let mut b=fixture(); b[10]^=1; assert_eq!(validate(&b),Err(Error::Checksum(0xfeca))); }
    #[test] fn corrupt_local() { let mut b=fixture(); b[0x64a]^=1; assert_eq!(validate(&b),Err(Error::Checksum(0x6c9))); }
    #[test] fn bcd() { assert_eq!(stored_hz([0x14,0x65,0x20]),Ok(146520000)); assert_eq!(bcd_khz([0xfa,0,0]),Err(Error::Bcd)); }
    #[test] fn bounds() { assert_eq!(record_offset(1),Ok(0x328a)); assert_eq!(record_offset(900),Ok(0x328a+899*32)); assert_eq!(record_offset(0),Err(Error::Channel)); assert_eq!(record_offset(901),Err(Error::Channel)); }
    #[test] fn partial_reads() { let b=fixture(); let mut r=Receiver::new(); r.feed(&b[..3]).unwrap(); r.feed(&b[3..10]).unwrap(); assert_eq!(r.acknowledge(),Ok(6)); for chunk in b[10..].chunks(31) { r.feed(chunk).unwrap(); } assert_eq!(r.image().unwrap(),b.as_slice()); }
    #[test] fn wrong_header_no_ack() { let mut r=Receiver::new(); assert_eq!(r.feed(&[0;10]),Err(Error::Model)); assert_eq!(r.acknowledge(),Err(Error::State)); }
    #[test] fn premature_ack() { let mut r=Receiver::new(); assert_eq!(r.acknowledge(),Err(Error::State)); }
    #[test] fn truncated_abort() { let b=fixture(); let mut r=Receiver::new(); r.feed(&b[..10]).unwrap(); r.acknowledge().unwrap(); r.feed(&b[10..20]).unwrap(); r.abort(); assert_eq!(r.image(),Err(Error::State)); }
    #[test] fn oversized_header() { let mut r=Receiver::new(); assert_eq!(r.feed(&[0;11]),Err(Error::Overflow)); }
    #[test] fn corrupt_receive() { let mut b=fixture(); b[10]^=1; let mut r=Receiver::new(); r.feed(&b[..10]).unwrap(); r.acknowledge().unwrap(); assert_eq!(r.feed(&b[10..]),Err(Error::Checksum(0xfeca))); }
}
