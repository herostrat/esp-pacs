#[doc = "Register `HT_SIG%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HT_SIG%s` writer"]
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
    #[doc = "Bit 7 - Bit 7 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_7(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:23 - Bits 8..23 (HT-SIG length/table field region; semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn length_or_field_8_23(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0xffff) as u16)
    }
    #[doc = "Bits 24:26 - Bits 24..26 (written as 0b111 in the common TX path; semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bits_24_26(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bit 27 - Bit 27 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_27(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 31 - Bit 31 (SGI-related HT-SIG bit; neutral naming)"]
    #[inline(always)]
    pub fn bit_31(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 7 - Bit 7 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_7(&mut self) -> crate::BitWriter<'_, HT_SIG_SPEC> {
        <crate::BitWriter<'_, HT_SIG_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:23 - Bits 8..23 (HT-SIG length/table field region; semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn length_or_field_8_23(&mut self) -> crate::FieldWriter<'_, HT_SIG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, HT_SIG_SPEC, 16, u16>>::new(self, 8)
    }
    #[doc = "Bits 24:26 - Bits 24..26 (written as 0b111 in the common TX path; semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bits_24_26(&mut self) -> crate::FieldWriter<'_, HT_SIG_SPEC, 3> {
        <crate::FieldWriter<'_, HT_SIG_SPEC, 3>>::new(self, 24)
    }
    #[doc = "Bit 27 - Bit 27 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_27(&mut self) -> crate::BitWriter<'_, HT_SIG_SPEC> {
        <crate::BitWriter<'_, HT_SIG_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 31 - Bit 31 (SGI-related HT-SIG bit; neutral naming)"]
    #[inline(always)]
    pub fn bit_31(&mut self) -> crate::BitWriter<'_, HT_SIG_SPEC> {
        <crate::BitWriter<'_, HT_SIG_SPEC>>::new(self, 31)
    }
}
#[doc = "`HT_SIG%s` register"]
pub struct HT_SIG_SPEC;
unsafe impl crate::RegisterSpec for HT_SIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
