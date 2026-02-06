# Rylan's HashMap utility library.

Largely copied from bevy_utils. Contains: 
 - FixedHashMap: `foldhash` map with fixed internal state. 
 - NoHashMap: HashMap with a hasher that just passes on a u64. 
 - TypeIdMap: Typedef for `NoHashMap<TypeId, V>`.
