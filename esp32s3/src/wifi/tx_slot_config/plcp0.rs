#[doc = "Register `PLCP0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PLCP0` writer"]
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
    #[doc = "Bits 0:19 - Lower 20 bits of the DMA descriptor address"]
    #[inline(always)]
    pub fn dma_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
    #[doc = "Bit 21 - Bit 21 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_21(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Bit 22 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_22(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 24:25 - Bits 24..25: 2-bit field (values 1..3); semantics not fully specified"]
    #[inline(always)]
    pub fn bits_24_25(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 27 - Bit 27 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_27(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Bit 28 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_28(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 30 - Marks this slot as valid"]
    #[inline(always)]
    pub fn slot_valid(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Marks this slot as ready for transmission"]
    #[inline(always)]
    pub fn slot_enabled(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:19 - Lower 20 bits of the DMA descriptor address"]
    #[inline(always)]
    pub fn dma_addr(&mut self) -> crate::FieldWriter<'_, PLCP0_SPEC, 20, u32> {
        <crate::FieldWriter<'_, PLCP0_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bit 21 - Bit 21 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_21(&mut self) -> crate::BitWriter<'_, PLCP0_SPEC> {
        <crate::BitWriter<'_, PLCP0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Bit 22 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_22(&mut self) -> crate::BitWriter<'_, PLCP0_SPEC> {
        <crate::BitWriter<'_, PLCP0_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 24:25 - Bits 24..25: 2-bit field (values 1..3); semantics not fully specified"]
    #[inline(always)]
    pub fn bits_24_25(&mut self) -> crate::FieldWriter<'_, PLCP0_SPEC, 2> {
        <crate::FieldWriter<'_, PLCP0_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 27 - Bit 27 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_27(&mut self) -> crate::BitWriter<'_, PLCP0_SPEC> {
        <crate::BitWriter<'_, PLCP0_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Bit 28 (semantics not fully specified; neutral name)"]
    #[inline(always)]
    pub fn bit_28(&mut self) -> crate::BitWriter<'_, PLCP0_SPEC> {
        <crate::BitWriter<'_, PLCP0_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 30 - Marks this slot as valid"]
    #[inline(always)]
    pub fn slot_valid(&mut self) -> crate::BitWriter<'_, PLCP0_SPEC> {
        <crate::BitWriter<'_, PLCP0_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Marks this slot as ready for transmission"]
    #[inline(always)]
    pub fn slot_enabled(&mut self) -> crate::BitWriter<'_, PLCP0_SPEC> {
        <crate::BitWriter<'_, PLCP0_SPEC>>::new(self, 31)
    }
}
#[doc = "`PLCP0` register"]
pub struct PLCP0_SPEC;
unsafe impl crate::RegisterSpec for PLCP0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
