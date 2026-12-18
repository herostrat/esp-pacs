#[doc = "Register `WIFI_INT_CLEAR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
}
#[doc = "`WIFI_INT_CLEAR` register"]
pub struct WIFI_INT_CLEAR_SPEC;
unsafe impl crate::RegisterSpec for WIFI_INT_CLEAR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
