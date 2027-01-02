use std::{net::SocketAddr, sync::Arc};

#[cfg(feature = "record")]
use bytes::Bytes;
use thiserror::Error;

#[cfg(feature = "proxy")]
use crate::common::data::{ActiveForwardingRule, ActiveProxyRule, ForwardingRuleConfig, ProxyRuleConfig};
#[cfg(feature = "record")]
use crate::common::data::{ActiveRecording, RecordingRuleConfig};
use crate::{
    common::data::{ActiveMock, ClosestMatch, MockDefinition, RequestRequirements},
    server::state::{self, HttpMockStateManager},
};

#[derive(Error, Debug)]
pub(super) enum ServerAdapterError {
    #[error("mock with ID {0} not found")]
    MockNotFound(usize),
    #[cfg(feature = "remote")]
    #[error("invalid mock definition: {0}")]
    InvalidMockDefinitionError(String),
    #[cfg(feature = "remote")]
    #[error("cannot serialize JSON: {0}")]
    JsonSerializationError(serde_json::error::Error),
    #[cfg(feature = "remote")]
    #[error("cannot deserialize JSON: {0}")]
    JsonDeserializationError(serde_json::error::Error),
    #[error("adapter error: {0}")]
    UpstreamError(String),
}

impl From<state::Error> for ServerAdapterError {
    fn from(err: state::Error) -> Self {
        Self::UpstreamError(err.to_string())
    }
}

#[cfg(feature = "remote")]
pub(super) mod remote;

/// Where a `MockServer` keeps its mocks: in this process or on a standalone server.
pub(super) enum ServerAdapter {
    Local {
        addr: SocketAddr,
        state: Arc<HttpMockStateManager>,
    },
    #[cfg(feature = "remote")]
    Remote(remote::RemoteMockServerAdapter),
}

#[cfg_attr(
    not(feature = "remote"),
    expect(clippy::unused_async, reason = "only a remote server has to be awaited")
)]
impl ServerAdapter {
    pub(super) fn host(&self) -> String {
        self.address().ip().to_string()
    }

    pub(super) fn port(&self) -> u16 {
        self.address().port()
    }

    pub(super) fn address(&self) -> &SocketAddr {
        match self {
            Self::Local { addr, .. } => addr,
            #[cfg(feature = "remote")]
            Self::Remote(adapter) => &adapter.addr,
        }
    }

    pub(super) async fn reset(&self) -> Result<(), ServerAdapterError> {
        match self {
            Self::Local { state, .. } => {
                state.reset();
                Ok(())
            }
            #[cfg(feature = "remote")]
            Self::Remote(adapter) => adapter.reset().await,
        }
    }

    pub(super) async fn create_mock(&self, mock: &MockDefinition) -> Result<ActiveMock, ServerAdapterError> {
        match self {
            Self::Local { state, .. } => Ok(state.add_mock(mock.clone())?),
            #[cfg(feature = "remote")]
            Self::Remote(adapter) => adapter.create_mock(mock).await,
        }
    }

    pub(super) async fn fetch_mock(&self, mock_id: usize) -> Result<ActiveMock, ServerAdapterError> {
        match self {
            Self::Local { state, .. } => state
                .read_mock(mock_id)
                .ok_or(ServerAdapterError::MockNotFound(mock_id)),
            #[cfg(feature = "remote")]
            Self::Remote(adapter) => adapter.fetch_mock(mock_id).await,
        }
    }

    pub(super) async fn delete_mock(&self, mock_id: usize) -> Result<(), ServerAdapterError> {
        match self {
            Self::Local { state, .. } => {
                state.delete_mock(mock_id)?;
                Ok(())
            }
            #[cfg(feature = "remote")]
            Self::Remote(adapter) => adapter.delete_mock(mock_id).await,
        }
    }

    pub(super) async fn set_up_to_n_times(&self, mock_id: usize, count: usize) -> Result<(), ServerAdapterError> {
        match self {
            Self::Local { state, .. } => {
                if state.set_up_to_n_times(mock_id, count)? {
                    Ok(())
                } else {
                    Err(ServerAdapterError::MockNotFound(mock_id))
                }
            }
            #[cfg(feature = "remote")]
            Self::Remote(adapter) => adapter.set_up_to_n_times(mock_id, count).await,
        }
    }

    pub(super) async fn verify(&self, rr: &RequestRequirements) -> Result<Option<ClosestMatch>, ServerAdapterError> {
        match self {
            Self::Local { state, .. } => Ok(state.verify(rr)),
            #[cfg(feature = "remote")]
            Self::Remote(adapter) => adapter.verify(rr).await,
        }
    }

    #[cfg(feature = "proxy")]
    pub(super) async fn create_forwarding_rule(
        &self,
        config: ForwardingRuleConfig,
    ) -> Result<ActiveForwardingRule, ServerAdapterError> {
        match self {
            Self::Local { state, .. } => Ok(state.create_forwarding_rule(config)?),
            Self::Remote(adapter) => adapter.create_forwarding_rule(config).await,
        }
    }

    #[cfg(feature = "proxy")]
    pub(super) async fn delete_forwarding_rule(&self, mock_id: usize) -> Result<(), ServerAdapterError> {
        match self {
            Self::Local { state, .. } => {
                state.delete_forwarding_rule(mock_id);
                Ok(())
            }
            Self::Remote(adapter) => adapter.delete_forwarding_rule(mock_id).await,
        }
    }

    #[cfg(feature = "proxy")]
    pub(super) async fn create_proxy_rule(
        &self,
        config: ProxyRuleConfig,
    ) -> Result<ActiveProxyRule, ServerAdapterError> {
        match self {
            Self::Local { state, .. } => Ok(state.create_proxy_rule(config)?),
            Self::Remote(adapter) => adapter.create_proxy_rule(config).await,
        }
    }

    #[cfg(feature = "proxy")]
    pub(super) async fn delete_proxy_rule(&self, mock_id: usize) -> Result<(), ServerAdapterError> {
        match self {
            Self::Local { state, .. } => {
                state.delete_proxy_rule(mock_id);
                Ok(())
            }
            Self::Remote(adapter) => adapter.delete_proxy_rule(mock_id).await,
        }
    }

    #[cfg(feature = "record")]
    pub(super) async fn create_recording(
        &self,
        mock: RecordingRuleConfig,
    ) -> Result<ActiveRecording, ServerAdapterError> {
        match self {
            Self::Local { state, .. } => Ok(state.create_recording(mock)),
            Self::Remote(adapter) => adapter.create_recording(mock).await,
        }
    }

    #[cfg(feature = "record")]
    pub(super) async fn delete_recording(&self, id: usize) -> Result<(), ServerAdapterError> {
        match self {
            Self::Local { state, .. } => {
                state.delete_recording(id);
                Ok(())
            }
            Self::Remote(adapter) => adapter.delete_recording(id).await,
        }
    }

    #[cfg(feature = "record")]
    pub(super) async fn export_recording(&self, id: usize) -> Result<Option<Bytes>, ServerAdapterError> {
        match self {
            Self::Local { state, .. } => Ok(state.export_recording(id)?),
            Self::Remote(adapter) => adapter.export_recording(id).await,
        }
    }

    #[cfg(feature = "record")]
    pub(super) async fn create_mocks_from_recording(
        &self,
        recording_file_content: &str,
    ) -> Result<Vec<usize>, ServerAdapterError> {
        match self {
            Self::Local { state, .. } => Ok(state.load_mocks_from_recording(recording_file_content)?),
            Self::Remote(adapter) => adapter.create_mocks_from_recording(recording_file_content).await,
        }
    }
}
