pub mod lmspec {
    pub mod common {
        pub mod v1 {
            tonic::include_proto!("lmspec.common.v1");
        }
    }

    pub mod academic {
        pub mod v1 {
            tonic::include_proto!("lmspec.academic.v1");
        }
    }

    pub mod classroom {
        pub mod v1 {
            tonic::include_proto!("lmspec.classroom.v1");
        }
    }

    pub mod assessment {
        pub mod v1 {
            tonic::include_proto!("lmspec.assessment.v1");
        }
    }

    pub mod files {
        pub mod v1 {
            tonic::include_proto!("lmspec.files.v1");
        }
    }

    pub mod provider {
        pub mod v1 {
            tonic::include_proto!("lmspec.provider.v1");
        }
    }

    pub mod sync {
        pub mod v1 {
            tonic::include_proto!("lmspec.sync.v1");
        }
    }

    pub mod tasks {
        pub mod v1 {
            tonic::include_proto!("lmspec.tasks.v1");
        }
    }

    pub mod workload {
        pub mod v1 {
            tonic::include_proto!("lmspec.workload.v1");
        }
    }
}

pub use lmspec::*;

pub const FILE_DESCRIPTOR_SET: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/lmspec.binpb"));

/// Per-RPC authorization. Only the selected upstream can verify a live credential.
pub mod authorization {
    use crate::common::v1::{AuthorizationPackage, authorization_package::Credential};
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use prost::Message;
    pub fn encode(package: &AuthorizationPackage) -> String {
        format!("LMSpec {}", URL_SAFE_NO_PAD.encode(package.encode_to_vec()))
    }
    pub fn decode(header: &[u8]) -> Option<AuthorizationPackage> {
        if header.len() > 6144 {
            return None;
        }
        let bytes = URL_SAFE_NO_PAD
            .decode(header.strip_prefix(b"LMSpec ")?)
            .ok()?;
        let package = AuthorizationPackage::decode(bytes.as_slice()).ok()?;
        let value = match package.credential.as_ref()? {
            Credential::BlackbaudSession(v)
            | Credential::GoogleAccessToken(v)
            | Credential::FixtureSubject(v) => v,
        };
        if package.instance_id.is_empty()
            || package.instance_id.len() > 128
            || value.is_empty()
            || !value.bytes().all(|b| b.is_ascii_graphic())
        {
            return None;
        }
        Some(package)
    }
    #[test]
    fn round_trip() {
        let package = AuthorizationPackage {
            instance_id: "school".into(),
            credential: Some(Credential::GoogleAccessToken("example".into())),
        };
        assert!(decode(encode(&package).as_bytes()) == Some(package));
        assert!(decode(b"Bearer other").is_none());
        assert!(decode(b"LMSpec ").is_none());
    }
}
