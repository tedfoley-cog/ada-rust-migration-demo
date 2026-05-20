-----------------------------------------------------------------------
--  Message_Types -- Tactical data-link message definitions
--
--  Models a simplified subset of Link-16-style J-series messages
--  used for track dissemination between command nodes.  Field sizes
--  and word packing reflect the real format's structure (75-bit
--  words) but use Ada integer types for readability.
--
--  Reference: MIL-STD-6016 (Link-16) message catalog (unclassified
--  structure; actual content is classified — only format is used here).
-----------------------------------------------------------------------

with Track_Types;  use Track_Types;

package Message_Types is

   --  J-series message identifiers (simplified subset).
   type J_Message_ID is
     (J2_0,    --  Indirect PPLI (Precise Participant Location)
      J3_0,    --  Reference point
      J3_2,    --  Air track
      J3_3,    --  Surface track
      J3_5,    --  Land track
      J7_0,    --  Track management (drop / transfer)
      J7_1);   --  Track quality report

   --  Fixed-point position encoding (simulates the 14-bit fields
   --  used in actual Link-16 words).
   type Link_Position is new Integer range -8192 .. 8191;
   --  Resolution ~ 1 nautical mile / 8192 = ~0.2 m per LSB.

   type Link_Velocity is new Integer range -1024 .. 1023;
   --  Resolution ~ 1 knot per LSB.

   type Track_Message is record
      Msg_ID   : J_Message_ID := J3_2;
      Track    : Track_ID     := Null_Track;
      Identity : IFF_Code     := Pending;
      Lat      : Link_Position := 0;
      Lon      : Link_Position := 0;
      Alt      : Link_Position := 0;
      Speed    : Link_Velocity := 0;
      Heading  : Link_Velocity := 0;
      Quality  : Track_Quality := 0;
   end record;

   --  Message buffer for outgoing transmission queue.
   Max_Messages : constant := 64;
   type Message_Index is range 1 .. Max_Messages;
   type Message_Buffer is array (Message_Index) of Track_Message;

end Message_Types;
