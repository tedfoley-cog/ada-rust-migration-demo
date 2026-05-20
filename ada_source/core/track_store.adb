-----------------------------------------------------------------------
--  Track_Store -- Body
-----------------------------------------------------------------------

package body Track_Store is

   Tracks   : Track_Array;
   Occupied : array (Track_Index) of Boolean := (others => False);
   Count    : Natural := 0;

   ----------------------------------------------------------------
   procedure Initialize is
   begin
      for I in Track_Index loop
         Tracks (I) := (ID          => Null_Track,
                        Source      => 1,
                        Identity    => Pending,
                        Threat      => None,
                        Quality     => 0,
                        State       => (X => 0.0, Y => 0.0, Z => 0.0,
                                        Vx => 0.0, Vy => 0.0, Vz => 0.0),
                        Last_Update => 0.0);
         Occupied (I) := False;
      end loop;
      Count := 0;
   end Initialize;

   ----------------------------------------------------------------
   procedure Insert
     (Track  : in  Track_Record;
      Slot   : out Track_Index;
      Ok     : out Boolean)
   is
   begin
      for I in Track_Index loop
         if not Occupied (I) then
            Tracks (I)   := Track;
            Occupied (I) := True;
            Count        := Count + 1;
            Slot         := I;
            Ok           := True;
            return;
         end if;
      end loop;
      --  Store is full.
      Slot := Track_Index'First;
      Ok   := False;
   end Insert;

   ----------------------------------------------------------------
   procedure Update
     (Slot  : in Track_Index;
      Track : in Track_Record)
   is
   begin
      if Occupied (Slot) then
         Tracks (Slot) := Track;
      end if;
   end Update;

   ----------------------------------------------------------------
   procedure Drop (Slot : in Track_Index) is
   begin
      if Occupied (Slot) then
         Tracks (Slot).ID := Null_Track;
         Occupied (Slot)  := False;
         Count            := Count - 1;
      end if;
   end Drop;

   ----------------------------------------------------------------
   function Get (Slot : Track_Index) return Track_Record is
   begin
      return Tracks (Slot);
   end Get;

   ----------------------------------------------------------------
   function Active_Count return Natural is
   begin
      return Count;
   end Active_Count;

   ----------------------------------------------------------------
   function Is_Occupied (Slot : Track_Index) return Boolean is
   begin
      return Occupied (Slot);
   end Is_Occupied;

end Track_Store;
