use std::mem::size_of;

use anyhow::{Ok, Result};
use cgmath::{vec2, vec3, Point3};
use vulkanalia::prelude::v1_0::*;

use crate::vulkan::{
    app::{copy_buffer, create_buffer},
    AppData,
};
use std::ptr::copy_nonoverlapping as memcpy;

pub type Vec2 = cgmath::Vector2<f32>;
pub type Vec3 = cgmath::Vector3<f32>;
pub type Mat4 = cgmath::Matrix4<f32>;

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct Vertex {
    pos: Vec2,
    color: Vec3,
}

impl Vertex {
    pub const fn new(pos: Vec2, color: Vec3) -> Self {
        Self { pos, color }
    }

    pub fn binding_description() -> vk::VertexInputBindingDescription {
        vk::VertexInputBindingDescription::builder()
            .binding(0)
            .stride(size_of::<Vertex>() as u32)
            .input_rate(vk::VertexInputRate::VERTEX)
            .build()
    }

    pub fn attribute_descriptions() -> [vk::VertexInputAttributeDescription; 2] {
        let pos = vk::VertexInputAttributeDescription::builder()
            .binding(0)
            .location(0)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(0)
            .build();
        let color = vk::VertexInputAttributeDescription::builder()
            .binding(0)
            .location(1)
            .format(vk::Format::R32G32B32_SFLOAT)
            .offset(size_of::<Vec2>() as u32)
            .build();
        [pos, color]
    }
}

pub unsafe fn create_vertex_buffer(
    instance: &Instance,
    device: &Device,
    data: &mut AppData,
) -> Result<()> {
    let size = (size_of::<Vertex>() * VERTICES.len()) as u64;

    let (staging_buffer, staging_buffer_memory) = create_buffer(
        instance,
        device,
        data,
        size,
        vk::BufferUsageFlags::TRANSFER_SRC,
        vk::MemoryPropertyFlags::HOST_COHERENT | vk::MemoryPropertyFlags::HOST_VISIBLE,
    )?;

    let memory = device.map_memory(staging_buffer_memory, 0, size, vk::MemoryMapFlags::empty())?;

    memcpy(VERTICES.as_ptr(), memory.cast(), VERTICES.len());

    device.unmap_memory(staging_buffer_memory);

    let (vertex_buffer, vertex_buffer_memory) = create_buffer(
        instance,
        device,
        data,
        size,
        vk::BufferUsageFlags::TRANSFER_DST | vk::BufferUsageFlags::VERTEX_BUFFER,
        vk::MemoryPropertyFlags::DEVICE_LOCAL,
    )?;

    copy_buffer(device, data, staging_buffer, vertex_buffer, size)?;

    data.vertex_buffer = vertex_buffer;
    data.vertex_buffer_memory = vertex_buffer_memory;

    device.destroy_buffer(staging_buffer, None);
    device.free_memory(staging_buffer_memory, None);

    Ok(())
}

// pub static VERTICES: [Vertex; 5] = [
//     Vertex::new(vec2(2.0, 5.0), vec3(1.0, 0.0, 0.0)),
//     Vertex::new(vec2(-2.0, -2.0), vec3(1.0, 0.0, 0.0)),
//     Vertex::new(vec2(1.0, 0.0), vec3(0.0, 1.0, 0.0)),
//     Vertex::new(vec2(0.0, 0.0), vec3(0.0, 0.0, 1.0)),
//     Vertex::new(vec2(0.0, 1.0), vec3(1.0, 1.0, 1.0)),
// ];
pub static VERTICES: [Vertex; 25] = [
    // y = -2
    Vertex::new(vec2(-2.0, -2.0), vec3(0.00, 0.00, 1.00)),
    Vertex::new(vec2(-1.0, -2.0), vec3(0.25, 0.00, 0.75)),
    Vertex::new(vec2(0.0, -2.0), vec3(0.50, 0.00, 0.50)),
    Vertex::new(vec2(1.0, -2.0), vec3(0.75, 0.00, 0.25)),
    Vertex::new(vec2(2.0, -2.0), vec3(1.00, 0.00, 0.00)),
    // y = -1
    Vertex::new(vec2(-2.0, -1.0), vec3(0.00, 0.25, 1.00)),
    Vertex::new(vec2(-1.0, -1.0), vec3(0.25, 0.25, 0.75)),
    Vertex::new(vec2(0.0, -1.0), vec3(0.50, 0.25, 0.50)),
    Vertex::new(vec2(1.0, -1.0), vec3(0.75, 0.25, 0.25)),
    Vertex::new(vec2(2.0, -1.0), vec3(1.00, 0.25, 0.00)),
    // y = 0
    Vertex::new(vec2(-2.0, 0.0), vec3(0.00, 0.50, 1.00)),
    Vertex::new(vec2(-1.0, 0.0), vec3(0.25, 0.50, 0.75)),
    Vertex::new(vec2(0.0, 0.0), vec3(0.50, 0.50, 0.50)),
    Vertex::new(vec2(1.0, 0.0), vec3(0.75, 0.50, 0.25)),
    Vertex::new(vec2(2.0, 0.0), vec3(1.00, 0.50, 0.00)),
    // y = 1
    Vertex::new(vec2(-2.0, 1.0), vec3(0.00, 0.75, 1.00)),
    Vertex::new(vec2(-1.0, 1.0), vec3(0.25, 0.75, 0.75)),
    Vertex::new(vec2(0.0, 1.0), vec3(0.50, 0.75, 0.50)),
    Vertex::new(vec2(1.0, 1.0), vec3(0.75, 0.75, 0.25)),
    Vertex::new(vec2(2.0, 1.0), vec3(1.00, 0.75, 0.00)),
    // y = 2
    Vertex::new(vec2(-2.0, 2.0), vec3(0.00, 1.00, 1.00)),
    Vertex::new(vec2(-1.0, 2.0), vec3(0.25, 1.00, 0.75)),
    Vertex::new(vec2(0.0, 2.0), vec3(0.50, 1.00, 0.50)),
    Vertex::new(vec2(1.0, 2.0), vec3(0.75, 1.00, 0.25)),
    Vertex::new(vec2(2.0, 2.0), vec3(1.00, 1.00, 0.00)),
];

pub unsafe fn update_vertex_buffer(
    instance: &Instance,
    device: &Device,
    data: &mut AppData,
) -> Result<()> {

    let size = (size_of::<Vertex>() * VERTICES.len()) as u64;

    // 1. Create a temporary CPU-visible staging buffer
    let (staging_buffer, staging_buffer_memory) = create_buffer(
        instance,
        device,
        data,
        size,
        vk::BufferUsageFlags::TRANSFER_SRC,
        vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
    )?;

    // 2. Map the staging memory
    let memory = device.map_memory(staging_buffer_memory, 0, size, vk::MemoryMapFlags::empty())?;

    // 3. Copy the vertices into the staging buffer
    memcpy(VERTICES.as_ptr(), memory.cast(), size as usize);

    // 4. Unmap
    device.unmap_memory(staging_buffer_memory);

    // 5. Copy staging buffer → EXISTING vertex buffer
    copy_buffer(device, data, staging_buffer, data.vertex_buffer, size)?;

    // 6. Destroy temporary staging resources
    device.destroy_buffer(staging_buffer, None);
    device.free_memory(staging_buffer_memory, None);

    Ok(())
}

#[repr(C)]
#[derive(Copy, Clone, Debug)]
/** This type is marked as `#[repr(C)]` */
pub struct UniformBufferObject {
    pub model: Mat4,
    pub view: Mat4,
    pub proj: Mat4,
    pub cam_pos: Point3<f32>,
}

// Creates one uniform buffer per swapchain image
pub unsafe fn create_uniform_buffers(
    instance: &Instance,
    device: &Device,
    data: &mut AppData,
) -> Result<()> {
    data.uniform_buffers.clear();
    data.uniform_buffers_memory.clear();

    for _ in 0..data.swapchain_images.len() {
        let (uniform_buffer, uniform_buffer_memory) = create_buffer(
            instance,
            device,
            data,
            size_of::<UniformBufferObject>() as u64,
            vk::BufferUsageFlags::UNIFORM_BUFFER,
            vk::MemoryPropertyFlags::HOST_COHERENT | vk::MemoryPropertyFlags::HOST_VISIBLE,
        )?;

        data.uniform_buffers.push(uniform_buffer);
        data.uniform_buffers_memory.push(uniform_buffer_memory);
    }

    Ok(())
}

pub unsafe fn create_compute_buffer(
    instance: &Instance,
    device: &Device,
    data: &mut AppData,
) -> Result<()> {
    let size = (size_of::<Vertex>() * VERTICES.len()) as u64;
    let usage = vk::BufferUsageFlags::VERTEX_BUFFER
        | vk::BufferUsageFlags::STORAGE_BUFFER
        | vk::BufferUsageFlags::TRANSFER_DST;
    let properties = vk::MemoryPropertyFlags::DEVICE_LOCAL
        | vk::MemoryPropertyFlags::HOST_COHERENT
        | vk::MemoryPropertyFlags::HOST_VISIBLE;

    {
        // Read In Buffer
        let (staging_buffer, staging_buffer_memory) = create_buffer(
            instance,
            device,
            data,
            size,
            vk::BufferUsageFlags::TRANSFER_SRC,
            vk::MemoryPropertyFlags::HOST_COHERENT | vk::MemoryPropertyFlags::HOST_VISIBLE,
        )?;

        let memory =
            device.map_memory(staging_buffer_memory, 0, size, vk::MemoryMapFlags::empty())?;

        memcpy(VERTICES.as_ptr(), memory.cast(), size as usize);

        device.unmap_memory(staging_buffer_memory);

        let (comp_vertex_buffer, comp_vertex_buffer_memory) =
            create_buffer(instance, device, data, size, usage, properties)?;

        copy_buffer(device, data, staging_buffer, comp_vertex_buffer, size)?;

        data.compute_in_buffer = comp_vertex_buffer;
        data.compt_buffer_memory_in = comp_vertex_buffer_memory;

        device.destroy_buffer(staging_buffer, None);
        device.free_memory(staging_buffer_memory, None);
    }
    /////
    {
        // Write Out Buffer
        let (staging_buffer, staging_buffer_memory) = create_buffer(
            instance,
            device,
            data,
            size,
            vk::BufferUsageFlags::TRANSFER_SRC,
            vk::MemoryPropertyFlags::HOST_COHERENT | vk::MemoryPropertyFlags::HOST_VISIBLE,
        )?;

        let memory =
            device.map_memory(staging_buffer_memory, 0, size, vk::MemoryMapFlags::empty())?;

        // memcpy(VERTICES.as_ptr(), memory.cast(), size as usize);

        device.unmap_memory(staging_buffer_memory);

        let (comp_vertex_buffer, comp_vertex_buffer_memory) =
            create_buffer(instance, device, data, size, usage, properties)?;

        copy_buffer(device, data, staging_buffer, comp_vertex_buffer, size)?;

        data.compute_out_buffer = comp_vertex_buffer;
        data.compt_buffer_memory_out = comp_vertex_buffer_memory;

        device.destroy_buffer(staging_buffer, None);
        device.free_memory(staging_buffer_memory, None);
    }
    Ok(())
}
