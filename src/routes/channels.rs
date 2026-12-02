use laravel::broadcast::Channels;

// The demo only broadcasts on public channels, which need no authorization...
pub fn routes(_channel: &mut Channels) {}
