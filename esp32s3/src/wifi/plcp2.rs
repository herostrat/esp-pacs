#[doc = "Register `PLCP2%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PLCP2%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 4 - Bit 4 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn unknown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 22:23 - Bits 22..23: table value or 0b01 in the no-table path; semantics not fully specified"]
    #[inline(always)]
    pub fn flags_22_23(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:27 - Bits 24..27: TXOP-related field; semantics not fully specified"]
    #[inline(always)]
    pub fn txop_27_24(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:29 - Bits 28..29: TXOP-related field; semantics not fully specified"]
    #[inline(always)]
    pub fn txop_29_28(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 4 - Bit 4 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn unknown(&mut self) -> crate::BitWriter<'_, PLCP2_SPEC> {
        <crate::BitWriter<'_, PLCP2_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 22:23 - Bits 22..23: table value or 0b01 in the no-table path; semantics not fully specified"]
    #[inline(always)]
    pub fn flags_22_23(&mut self) -> crate::FieldWriter<'_, PLCP2_SPEC, 2> {
        <crate::FieldWriter<'_, PLCP2_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 24:27 - Bits 24..27: TXOP-related field; semantics not fully specified"]
    #[inline(always)]
    pub fn txop_27_24(&mut self) -> crate::FieldWriter<'_, PLCP2_SPEC, 4> {
        <crate::FieldWriter<'_, PLCP2_SPEC, 4>>::new(self, 24)
    }
    #[doc = "Bits 28:29 - Bits 28..29: TXOP-related field; semantics not fully specified"]
    #[inline(always)]
    pub fn txop_29_28(&mut self) -> crate::FieldWriter<'_, PLCP2_SPEC, 2> {
        <crate::FieldWriter<'_, PLCP2_SPEC, 2>>::new(self, 28)
    }
}
#[doc = "`PLCP2%s` register"]
pub struct PLCP2_SPEC;
unsafe impl crate::RegisterSpec for PLCP2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
