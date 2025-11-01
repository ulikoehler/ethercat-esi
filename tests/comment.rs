use ethercat_esi::EtherCatInfo;

#[test]
fn parses_optional_device_comment() {
    // Minimal ESI with a Device Comment
    let xml = r##"
        <EtherCATInfo Version="1.0">
          <Vendor>
            <Id>#x00000002</Id>
            <Name>Demo Vendor</Name>
          </Vendor>
          <Descriptions>
            <Groups/>
            <Devices>
              <Device>
                <Type ProductCode="#x1" RevisionNo="#x1">Demo Device</Type>
                <Name>Device Name</Name>
                <Comment>This is a demo device.</Comment>
              </Device>
            </Devices>
          </Descriptions>
        </EtherCATInfo>
    "##;

    let esi = EtherCatInfo::from_xml_str(xml).expect("parse ESI");
    assert_eq!(esi.description.devices.len(), 1);
    let dev = &esi.description.devices[0];
    assert_eq!(dev.desc, "Demo Device");
    assert_eq!(dev.comment.as_deref(), Some("This is a demo device."));
}

#[test]
fn device_comment_is_optional() {
    // Same as above but without Comment tag
    let xml = r##"
        <EtherCATInfo Version="1.0">
          <Vendor>
            <Id>#x00000002</Id>
            <Name>Demo Vendor</Name>
          </Vendor>
          <Descriptions>
            <Groups/>
            <Devices>
              <Device>
                <Type ProductCode="#x1" RevisionNo="#x1">Demo Device</Type>
                <Name>Device Name</Name>
              </Device>
            </Devices>
          </Descriptions>
        </EtherCATInfo>
    "##;

    let esi = EtherCatInfo::from_xml_str(xml).expect("parse ESI");
    let dev = &esi.description.devices[0];
    assert!(dev.comment.is_none());
}
