use lor_recovered::{
    mount::mount_list_bytes,
    projection::{item_display, snapshot, write_trace, Token::*},
    records::{FieldValue, Mount},
};

const ITEM:Mount<'static>=Mount{name:"docs",host:"synthetic",guest:"/mnt/docs",read_only:false};

#[test]
fn trace_only_writes_present_members(){
    assert_eq!(write_trace(&[]), [BeginList,EndList]);
    let rw=write_trace(&[ITEM]);
    assert_eq!(rw,[
        BeginList, BeginItem,
        Key("name"),Colon,Value(FieldValue::Text("docs")),
        Comma,Key("host"),Colon,Value(FieldValue::HostPath("synthetic")),
        Comma,Key("guest"),Colon,Value(FieldValue::Text("/mnt/docs")),
        EndItem,EndList
    ]);
    let ro=Mount{read_only:true,..ITEM};
    let both=write_trace(&[ITEM,ro]);
    assert_eq!(both.iter().filter(|t| **t==Key("read_only")).count(),1);
    assert!(both.windows(3).any(|s|s==[EndItem,Comma,BeginItem]));
    assert!(both.ends_with(&[Comma,Key("read_only"),Colon,Value(FieldValue::Boolean(true)),EndItem,EndList]));
}

#[test]
fn formatting_and_size_agree_on_single_items(){
    for target in ["/mnt/docs","/home/agent/档案","/mnt/📁"] {
        for read_only in [false,true] {
            let value=Mount{guest:target,read_only,..ITEM};
            let s = item_display(value);
            assert_eq!(s.len(),mount_list_bytes(&[value]));
            assert_eq!(s.ends_with(":ro"),read_only);
            assert!(!s.contains(value.host));
        }
    }
}

#[test]
fn copied_data_outlives_the_lookup(){
    assert!(snapshot(None).is_none());
    let saved={
        let local=String::from("local");
        let tmp=Mount{name:&local,read_only:true,..ITEM};
        snapshot(Some(&tmp)).unwrap()
    };
    assert_eq!(saved.name,"local");
    assert_eq!(saved.host,ITEM.host);
    assert_eq!(saved.guest,ITEM.guest);
    assert!(saved.read_only);
}
