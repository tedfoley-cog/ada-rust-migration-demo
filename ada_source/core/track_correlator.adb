-----------------------------------------------------------------------
--  Track_Correlator -- Body
-----------------------------------------------------------------------

with Ada.Numerics.Long_Elementary_Functions;
with Track_Store;

package body Track_Correlator is

   package EF renames Ada.Numerics.Long_Elementary_Functions;

   ----------------------------------------------------------------
   function Distance (A, B : Kinematic_State) return Long_Float is
      Dx : constant Long_Float := Long_Float (A.X) - Long_Float (B.X);
      Dy : constant Long_Float := Long_Float (A.Y) - Long_Float (B.Y);
      Dz : constant Long_Float := Long_Float (A.Z) - Long_Float (B.Z);
   begin
      return EF.Sqrt (Dx * Dx + Dy * Dy + Dz * Dz);
   end Distance;

   ----------------------------------------------------------------
   function Velocity_Residual (A, B : Kinematic_State) return Long_Float is
      Dvx : constant Long_Float :=
        Long_Float (A.Vx) - Long_Float (B.Vx);
      Dvy : constant Long_Float :=
        Long_Float (A.Vy) - Long_Float (B.Vy);
      Dvz : constant Long_Float :=
        Long_Float (A.Vz) - Long_Float (B.Vz);
   begin
      return EF.Sqrt (Dvx * Dvx + Dvy * Dvy + Dvz * Dvz);
   end Velocity_Residual;

   ----------------------------------------------------------------
   procedure Correlate
     (Report : in  Track_Record;
      Result : out Correlation_Result;
      Slot   : out Track_Index)
   is
      Best_Dist : Long_Float := Long_Float'Last;
      Best_Slot : Track_Index := Track_Index'First;
      Found     : Boolean := False;
   begin
      --  Scan all occupied slots for nearest neighbour within gate.
      for I in Track_Index loop
         if Track_Store.Is_Occupied (I) then
            declare
               Existing : constant Track_Record := Track_Store.Get (I);
               D        : constant Long_Float :=
                 Distance (Report.State, Existing.State);
               V        : constant Long_Float :=
                 Velocity_Residual (Report.State, Existing.State);
            begin
               if D < Long_Float (Position_Gate) and then
                  V < Long_Float (Velocity_Gate) and then
                  D < Best_Dist
               then
                  Best_Dist := D;
                  Best_Slot := I;
                  Found     := True;
               end if;
            end;
         end if;
      end loop;

      if Found then
         Result := Correlated;
         Slot   := Best_Slot;
      else
         --  No correlation — seed a new track.
         declare
            Ok : Boolean;
         begin
            Track_Store.Insert (Report, Slot, Ok);
            if Ok then
               Result := New_Track;
            else
               Result := Gate_Failed;
               Slot   := Track_Index'First;
            end if;
         end;
      end if;
   end Correlate;

end Track_Correlator;
