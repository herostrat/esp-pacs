#[doc = "Register `PMD%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - Sub error code, bits 0..7 (interpretation not confirmed)"]
    #[inline(always)]
    pub fn sub_error(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 12:15 - Error class, bits 12..15"]
    #[inline(always)]
    pub fn error(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - TXOP error nibble, bits 28..31"]
    #[inline(always)]
    pub fn txop_error(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
#[doc = "`PMD%s` register"]
pub struct PMD_SPEC;
unsafe impl crate::RegisterSpec for PMD_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
