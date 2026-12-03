//! 三角网格交换的统一公共入口。

mod brep;
mod codec;
mod error;
mod model;
pub(crate) mod obj;
mod stl;

pub use brep::exchange_mesh_from_brep;
pub use codec::{decode_mesh, discover_mesh_attachments, encode_mesh};
pub use error::MeshExchangeError;
pub use model::{
    ExchangeMaterial, ExchangeMesh, ExchangeMeshAttributes, ExchangeSubmesh,
    MeshAttributeLoss, MeshExchangeAttachment, MeshExchangeMetadata, MeshExchangeOptions,
    MeshExchangePayload, MeshFormat, MeshLengthUnit,
};
pub use stl::detect_stl_format;
