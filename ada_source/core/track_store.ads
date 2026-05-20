-----------------------------------------------------------------------
--  Track_Store -- Fixed-size track database.
--
--  Maintains up to Max_Tracks simultaneous tracks in a pre-allocated
--  array.  Slots are reused after a track is dropped.  Thread safety
--  is the caller's responsibility (this is a library-level package,
--  not a protected object — typical of Ada 95 embedded style).
-----------------------------------------------------------------------

with Track_Types;  use Track_Types;

package Track_Store is

   procedure Initialize;
   --  Zero all slots and reset the active count.

   procedure Insert
     (Track  : in  Track_Record;
      Slot   : out Track_Index;
      Ok     : out Boolean);
   --  Insert a new track.  Returns the slot index and Ok = True on
   --  success.  If the store is full, Ok = False and Slot is undefined.

   procedure Update
     (Slot  : in Track_Index;
      Track : in Track_Record);
   --  Overwrite the track at the given slot.

   procedure Drop (Slot : in Track_Index);
   --  Mark the slot as empty, decrement active count.

   function Get (Slot : Track_Index) return Track_Record;
   --  Return the track at the given slot.

   function Active_Count return Natural;
   --  Number of currently occupied slots.

   function Is_Occupied (Slot : Track_Index) return Boolean;
   --  True if the slot holds a live track.

end Track_Store;
