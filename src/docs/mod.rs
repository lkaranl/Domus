use utoipa::OpenApi;
use crate::modules::inventory::handlers as inventory_handlers;
use crate::modules::calendar::handlers as calendar_handlers;
use crate::modules::devices::handlers as devices_handlers;
use crate::modules::monitoring::handlers as monitoring_handlers;

#[derive(OpenApi)]
#[openapi(
    paths(
        inventory_handlers::ping,
        calendar_handlers::ping,
        devices_handlers::ping,
        monitoring_handlers::ping,
    ),
    components(
        schemas(
            inventory_handlers::PingResponse,
            calendar_handlers::PingResponse,
            devices_handlers::PingResponse,
            monitoring_handlers::PingResponse,
        )
    ),
    tags(
        (name = "Inventory", description = "Gestão de inventário e lista de compras"),
        (name = "Calendar", description = "Calendário, clima e lembretes"),
        (name = "Devices", description = "Controle de dispositivos e automação"),
        (name = "Monitoring", description = "Monitoramento do servidor e rede"),
    )
)]
pub struct ApiDoc;
