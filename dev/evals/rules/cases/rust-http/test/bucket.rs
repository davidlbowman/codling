// needs: aws-sdk-s3, tonic
use aws_sdk_s3::Client;
use aws_sdk_s3::error::SdkError;
use aws_sdk_s3::operation::put_object::PutObjectError;
use aws_sdk_s3::primitives::ByteStream;
use tonic::transport::{Channel, Endpoint, Error};

pub struct Archive {
    storage: Client,
    bucket: String,
}

impl Archive {
    pub fn key(year: u16, name: &str) -> String {
        format!("{year}/{}", name.to_lowercase().replace(' ', "-"))
    }

    pub async fn put(&self, key: &str, bytes: Vec<u8>) -> Result<(), SdkError<PutObjectError>> {
        let object = self.storage.put_object().bucket(&self.bucket).key(key); //?
        object.body(ByteStream::from(bytes)).send().await.map(drop) //~
    }

    pub async fn has(&self, key: &str) -> bool {
        self.storage.head_object().bucket(&self.bucket).key(key).send().await.is_ok() //~
    }
}

pub async fn indexer(address: &'static str) -> Result<Channel, Error> {
    let endpoint = Endpoint::from_static(address); //?
    endpoint.connect().await //~
}
