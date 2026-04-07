use crate::route::Route;

#[derive(Clone, Debug, PartialEq)]
pub struct ServiceCatalogEntry {
    pub id: &'static str,
    pub title: &'static str,
    pub status: &'static str,
    pub status_tone: &'static str,
    pub home_desc: &'static str,
    pub services_desc: &'static str,
    pub console_desc: &'static str,
    pub marketing_route: Route,
    pub console_route: Route,
}

pub fn platform_services() -> Vec<ServiceCatalogEntry> {
    vec![
        ServiceCatalogEntry {
            id: "acg",
            title: "应用控制网关",
            status: "Live",
            status_tone: "live",
            home_desc: "集中管理应用控制网关配置：定义 upstream target、路径策略与接入标识，并交由真实网关系统执行。",
            services_desc: "提供应用控制网关的配置与管理能力。你可以先建立 upstream target，再由入口配置引用它，并交给真实网关系统负责具体流量处理。",
            console_desc: "应用控制网关控制台，已具备多页结构雏形。",
            marketing_route: Route::ServicesAcg {},
            console_route: Route::ConsoleAcg {},
        },
        ServiceCatalogEntry {
            id: "ddp",
            title: "欺骗防御平台",
            status: "Preview",
            status_tone: "preview",
            home_desc: "面向欺骗防御场景的资源编排、接入管理与分析控制面，逐步形成完整平台。",
            services_desc: "面向欺骗防御平台的资源组织、代理接入、流量采集与分析运营能力。当前已具备营销面与控制台骨架。",
            console_desc: "欺骗防御平台控制台骨架已建立，后续扩展资源、流量与分析多页系统。",
            marketing_route: Route::ServicesDdp {},
            console_route: Route::ConsoleDdp {},
        },
    ]
}

pub fn find_service(id: &str) -> Option<ServiceCatalogEntry> {
    platform_services()
        .into_iter()
        .find(|service| service.id == id)
}
