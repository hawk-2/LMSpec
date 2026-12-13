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
