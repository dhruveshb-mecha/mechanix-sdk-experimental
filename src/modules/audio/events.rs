use std::{
    sync::mpsc::{Receiver, RecvError, RecvTimeoutError, Sender, TryRecvError},
    thread::JoinHandle,
    time::Duration,
};

use crate::modules::audio::{AudioDevice, AudioState};

#[derive(Debug, Clone)]
pub enum AudioEvent {
    DevicesChanged(Vec<AudioDevice>),
    StateChanged(AudioState),
}

#[derive(Debug)]
pub struct AudioEventListener {
    receiver: Receiver<AudioEvent>,
    stop_tx: Option<Sender<()>>,
    worker: Option<JoinHandle<()>>,
}

impl AudioEventListener {
    pub(crate) fn new(
        receiver: Receiver<AudioEvent>,
        stop_tx: Sender<()>,
        worker: JoinHandle<()>,
    ) -> Self {
        Self {
            receiver,
            stop_tx: Some(stop_tx),
            worker: Some(worker),
        }
    }

    pub fn recv(&self) -> Result<AudioEvent, RecvError> {
        self.receiver.recv()
    }

    pub fn try_recv(&self) -> Result<AudioEvent, TryRecvError> {
        self.receiver.try_recv()
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Result<AudioEvent, RecvTimeoutError> {
        self.receiver.recv_timeout(timeout)
    }
}

impl Drop for AudioEventListener {
    fn drop(&mut self) {
        if let Some(stop_tx) = self.stop_tx.take() {
            let _ = stop_tx.send(());
        }

        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
