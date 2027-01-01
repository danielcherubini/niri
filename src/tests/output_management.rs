use super::*;

#[test]
fn finished_output_configuration_is_not_cancelled_by_resulting_output_change() {
    let mut f = Fixture::new();
    f.add_output(1, (1920, 1080));
    let id = f.add_client();

    // Initialize the protocol's current output snapshot through its real path.
    f.niri_state().niri.ipc_outputs_changed = true;
    f.niri_state().refresh_ipc_outputs();
    f.roundtrip(id);

    {
        let client = f.client(id);
        let manager = client.state.output_manager.clone().unwrap();
        let serial = client.state.output_manager_serial;
        let head = client.state.output_heads[0].clone();
        let configuration = manager.create_configuration(serial, &client.qh, ());
        configuration
            .enable_head(&head, &client.qh, ())
            .set_position(0, 0);
        configuration.test();
        client.connection.flush().unwrap();
    }
    f.roundtrip(id);
    assert_eq!(
        f.client(id).state.output_events,
        [OutputEvent::Succeeded]
    );

    // A real output-state notification following the configuration must not
    // cancel a configuration which has already succeeded.
    let outputs = f.state.server.state.backend.ipc_outputs();
    for output in outputs.lock().unwrap().values_mut() {
        output.vrr_enabled = !output.vrr_enabled;
    }
    f.niri_state().niri.ipc_outputs_changed = true;
    f.niri_state().refresh_ipc_outputs();
    f.roundtrip(id);

    assert_eq!(
        f.client(id).state.output_events,
        [OutputEvent::Succeeded]
    );
}

#[test]
fn ongoing_output_configuration_is_cancelled_by_resulting_output_change() {
    let mut f = Fixture::new();
    f.add_output(1, (1920, 1080));
    let id = f.add_client();

    f.niri_state().niri.ipc_outputs_changed = true;
    f.niri_state().refresh_ipc_outputs();
    f.roundtrip(id);

    {
        let client = f.client(id);
        let manager = client.state.output_manager.clone().unwrap();
        let serial = client.state.output_manager_serial;
        let head = client.state.output_heads[0].clone();
        let configuration = manager.create_configuration(serial, &client.qh, ());
        configuration.enable_head(&head, &client.qh, ());
        // Do not apply or test: this configuration is still ongoing.
        client.connection.flush().unwrap();
    }
    f.roundtrip(id);
    assert!(f.client(id).state.output_events.is_empty());

    let outputs = f.state.server.state.backend.ipc_outputs();
    for output in outputs.lock().unwrap().values_mut() {
        output.vrr_enabled = !output.vrr_enabled;
    }
    f.niri_state().niri.ipc_outputs_changed = true;
    f.niri_state().refresh_ipc_outputs();
    f.roundtrip(id);

    assert_eq!(f.client(id).state.output_events, [OutputEvent::Cancelled]);
}

#[derive(Debug, PartialEq, Eq)]
pub enum OutputEvent {
    Succeeded,
    Cancelled,
    Failed,
}
