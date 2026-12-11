//! The async containers a scenario built, each through the trait its kind
//! implements, as code generic over async containers would.

use snapfit::{AsyncContainer, AsyncFallibleContainer, BuildError};

use crate::async_containers::AsyncShopContainer;
use crate::async_containers::bank::BankContainer;
use crate::async_containers::kiosk::{KioskContainer, OfflineKioskContainer};
use crate::async_containers::office::OfficeContainer;

#[derive(Default)]
pub struct AsyncContainers {
    shop: Option<AsyncShopContainer>,
    office: Option<OfficeContainer>,
    bank: Option<BankContainer>,
    kiosk: Option<KioskContainer>,
    kiosk_failure: Option<BuildError>,
}

async fn built<C: AsyncContainer>() -> C {
    C::new().await
}

async fn tried<C: AsyncFallibleContainer>() -> Result<C, BuildError> {
    C::try_new().await
}

impl AsyncContainers {
    pub async fn build_shop(&mut self) {
        self.shop = Some(built().await);
    }

    /// The shop built elsewhere, such as on another thread.
    pub fn keep_shop(&mut self, shop: AsyncShopContainer) {
        self.shop = Some(shop);
    }

    pub async fn build_office(&mut self) {
        self.office = Some(built().await);
    }

    /// The bank built elsewhere, such as on another thread.
    pub fn keep_bank(&mut self, bank: BankContainer) {
        self.bank = Some(bank);
    }

    pub async fn build_kiosk(&mut self) {
        self.kiosk = Some(tried().await.expect("the kiosk's terminal connects"));
    }

    pub async fn build_offline_kiosk(&mut self) {
        self.kiosk_failure = tried::<OfflineKioskContainer>().await.err();
    }

    pub fn shop(&self) -> &AsyncShopContainer {
        self.shop
            .as_ref()
            .expect("the async shop must be built before Then assertions")
    }

    pub fn office(&self) -> &OfficeContainer {
        self.office
            .as_ref()
            .expect("the office must be built before Then assertions")
    }

    pub fn bank(&self) -> &BankContainer {
        self.bank
            .as_ref()
            .expect("the bank must be built before Then assertions")
    }

    pub fn kiosk(&self) -> &KioskContainer {
        self.kiosk
            .as_ref()
            .expect("the kiosk must be built before Then assertions")
    }

    pub fn kiosk_failure(&self) -> &BuildError {
        self.kiosk_failure
            .as_ref()
            .expect("the offline kiosk must have failed to build before Then assertions")
    }
}
