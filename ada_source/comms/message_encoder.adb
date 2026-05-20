-----------------------------------------------------------------------
--  Message_Encoder -- Body
-----------------------------------------------------------------------

package body Message_Encoder is

   --  Conversion constants.
   Position_Scale : constant Long_Float := 0.2;
   --  Meters per LSB in the Link-16 position field.

   Velocity_Scale : constant Long_Float := 0.514_444;
   --  Meters per second per knot (1 knot = 0.514444 m/s).

   ----------------------------------------------------------------
   function Quantize_Position (Value : Meters) return Link_Position is
      Scaled : constant Long_Float := Long_Float (Value) / Position_Scale;
   begin
      if Scaled > Long_Float (Link_Position'Last) then
         return Link_Position'Last;
      elsif Scaled < Long_Float (Link_Position'First) then
         return Link_Position'First;
      else
         return Link_Position (Long_Float'Rounding (Scaled));
      end if;
   end Quantize_Position;

   ----------------------------------------------------------------
   function Quantize_Velocity
     (Value : Meters_Per_Second) return Link_Velocity
   is
      Knots  : constant Long_Float := Long_Float (Value) / Velocity_Scale;
   begin
      if Knots > Long_Float (Link_Velocity'Last) then
         return Link_Velocity'Last;
      elsif Knots < Long_Float (Link_Velocity'First) then
         return Link_Velocity'First;
      else
         return Link_Velocity (Long_Float'Rounding (Knots));
      end if;
   end Quantize_Velocity;

   ----------------------------------------------------------------
   function Select_Message_ID
     (Track : Track_Record) return J_Message_ID
   is
      Alt_M : constant Long_Float := Long_Float (Track.State.Z);
      Spd   : constant Long_Float :=
        Long_Float (Track.State.Vx) * Long_Float (Track.State.Vx) +
        Long_Float (Track.State.Vy) * Long_Float (Track.State.Vy);
   begin
      if Alt_M > 100.0 then
         return J3_2;   --  Air track (altitude > 100 m)
      elsif Spd < 1.0 then
         return J3_5;   --  Land track (nearly stationary on ground)
      else
         return J3_3;   --  Surface track (moving, low altitude)
      end if;
   end Select_Message_ID;

   ----------------------------------------------------------------
   procedure Encode
     (Track : in  Track_Record;
      Msg   : out Track_Message)
   is
   begin
      Msg.Msg_ID   := Select_Message_ID (Track);
      Msg.Track    := Track.ID;
      Msg.Identity := Track.Identity;
      Msg.Lat      := Quantize_Position (Track.State.Y);
      Msg.Lon      := Quantize_Position (Track.State.X);
      Msg.Alt      := Quantize_Position (Track.State.Z);
      Msg.Speed    := Quantize_Velocity (Track.State.Vx);
      Msg.Heading  := Quantize_Velocity (Track.State.Vy);
      Msg.Quality  := Track.Quality;
   end Encode;

end Message_Encoder;
