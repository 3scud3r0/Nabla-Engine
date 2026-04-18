struct DrawIndexedIndirectArgs {
    index_count: atomic<u32>,
    instance_count: atomic<u32>,
    first_index: atomic<u32>,
    base_vertex: atomic<i32>,
    first_instance: atomic<u32>,
};

@group(0) @binding(0) var<storage, read_write> args: array<u32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    if gid.x == 0u {
        args[0] = 0u;
        args[1] = 1u;
        args[2] = 0u;
        args[3] = 0u;
        args[4] = 0u;
    }
}
