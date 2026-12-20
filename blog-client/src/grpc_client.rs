use blog_proto::v1::blog_service_client::BlogServiceClient;
use tonic::transport::{Channel, Error};

pub struct GrpcClient {
    client: BlogServiceClient<Channel>,
}

impl GrpcClient {
    pub async fn connect(address: String) -> Result<Self, Error> {
        let client = BlogServiceClient::connect(address).await?;
        Ok(Self { client })
    }
}
