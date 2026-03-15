# auto-systemd-installer

This crate is a simple way to generate systemd service files for your apps.

## Example

```bash
$ auto_systemd_installer --user \
    --restart \
    --enable \
    --service-name hello \
    /bin/bash \
    --args="-c 'while :;do sleep 1 ; echo hello; done'"

Written a file to: "/home/andrii/.config/systemd/user/hello.service"
Reloaded services
Service hello.service restarted
Service hello.service enabled
```
