-----------------------------------------------------------------------
--  Message_Encoder -- Encodes Track_Records into Link-16 style
--                     Track_Messages for data-link transmission.
-----------------------------------------------------------------------

with Track_Types;    use Track_Types;
with Message_Types;  use Message_Types;

package Message_Encoder is

   procedure Encode
     (Track : in  Track_Record;
      Msg   : out Track_Message);
   --  Convert a Track_Record to a Link-16 track message.  Position
   --  and velocity are quantized to the Link_Position / Link_Velocity
   --  integer ranges.

   function Select_Message_ID
     (Track : Track_Record) return J_Message_ID;
   --  Choose the appropriate J-series message type based on the
   --  track's altitude and velocity profile.

   function Quantize_Position (Value : Meters) return Link_Position;
   --  Map a metric position to the 14-bit Link-16 encoding.

   function Quantize_Velocity
     (Value : Meters_Per_Second) return Link_Velocity;
   --  Map a metric velocity to the 10-bit Link-16 encoding.

end Message_Encoder;
