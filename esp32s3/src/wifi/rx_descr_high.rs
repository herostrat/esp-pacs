#[doc = "Register `RX_DESCR_HIGH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_DESCR_HIGH` writer"]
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
    #[doc = "Bits 22:29 - Packed RX descriptor field (255<<22 = 0x3fc00000, bits 22..29)"]
    #[inline(always)]
    pub fn rx_descr_high(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 22:29 - Packed RX descriptor field (255<<22 = 0x3fc00000, bits 22..29)"]
    #[inline(always)]
    pub fn rx_descr_high(&mut self) -> crate::FieldWriter<'_, RX_DESCR_HIGH_SPEC, 8> {
        <crate::FieldWriter<'_, RX_DESCR_HIGH_SPEC, 8>>::new(self, 22)
    }
}
#[doc = "`RX_DESCR_HIGH` register"]
pub struct RX_DESCR_HIGH_SPEC;
unsafe impl crate::RegisterSpec for RX_DESCR_HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
