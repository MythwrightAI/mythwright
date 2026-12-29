//! Leave for the factory's bot to say in a channel what came of what an
//! agent asked for in a turn of its own there
//! (`Channels::may_be_told`): asked of who is in the channel, and of no
//! scope and no turn in hand.

use kernel::{ErrorKind, Principal};

use crate::{Rig, ada, agent, own};

#[tokio::test]
async fn an_agent_in_a_channel_is_told_there_holding_no_scope_of_the_channels_and_with_nothing_in_hand() {
    let rig = Rig::new().await;
    let channels = &rig.channels;
    let helper = agent("helper", &["records"]);
    let open = channels.create("work", Some("shop"), "", &ada()).await.unwrap();
    let kept = channels.create_kept("Hiring", Some("shop"), "", &ada()).await.unwrap();
    for channel in [&open, &kept] {
        // Not in it, it is answered as of a channel that is not there.
        let refused = channels.may_be_told(&channel.id, &helper).await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::NotFound, "{refused}");
        channels.bring(&own(), &channel.id, "helper").await.unwrap();
        let leave = channels.may_be_told(&channel.id, &helper).await.unwrap();
        assert_eq!((leave.channel(), leave.writes()), (Some(channel.id.as_str()), true));
        // Its own key reads and writes nothing there by it.
        assert!(channels.may_read(&channel.id, &helper).await.is_err());
        assert!(channels.may_write(&channel.id, &helper).await.is_err());

        let closed = Principal { opens: kernel::Opens::nothing(), ..helper.clone() };
        let refused = channels.may_be_told(&channel.id, &closed).await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::NotFound, "its project is not open to it: {refused}");
        channels.archive(&own(), &channel.id, &ada()).await.unwrap();
        let refused = channels.may_be_told(&channel.id, &helper).await.unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Conflict, "it is archived: {refused}");
    }
    assert!(channels.may_be_told("ch_nonesuch", &helper).await.is_err());
}

#[tokio::test]
async fn a_channel_is_called_by_its_id_and_its_name_and_by_no_others() {
    let rig = Rig::new().await;
    let channels = &rig.channels;
    let work = channels.create("work", None, "", &ada()).await.unwrap();
    let other = channels.create("other", None, "", &ada()).await.unwrap();
    // A step may have said where a turn is by the name; whoever asks says either.
    for turns in [work.id.as_str(), "work"] {
        for said in [work.id.as_str(), "work", "#work"] {
            assert!(channels.is_called(turns, said).await, "{turns} is {said}");
        }
        for said in [other.id.as_str(), "other", "ch_nonesuch", ""] {
            assert!(!channels.is_called(turns, said).await, "{turns} is not {said}");
        }
    }
    // One that is gone is still the one its id says.
    assert!(channels.is_called("ch_gone", "ch_gone").await);
}
