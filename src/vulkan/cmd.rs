use anyhow::Result;

use vulkanalia::{
    prelude::v1_0::*,
    vk::{BufferMemoryBarrier, ImageMemoryBarrier, MemoryBarrier},
};

use crate::vulkan::{obj::VERTICES, AppData};

pub unsafe fn create_command_buffers(device: &Device, data: &mut AppData) -> Result<()> {
    let allocate_info = vk::CommandBufferAllocateInfo::builder()
        .command_pool(data.command_pool)
        .level(vk::CommandBufferLevel::PRIMARY)
        .command_buffer_count(data.framebuffers.len() as u32);

    data.command_buffers = device.allocate_command_buffers(&allocate_info)?;

    // Creation of command ?
    for (i, command_buffer) in data.command_buffers.iter().enumerate() {
        let inheritance = vk::CommandBufferInheritanceInfo::builder();
        let info = vk::CommandBufferBeginInfo::builder()
            .flags(vk::CommandBufferUsageFlags::empty()) // Optional.
            .inheritance_info(&inheritance); // Optional. only for CommandBufferLevel::SECONDARY

        device.begin_command_buffer(*command_buffer, &info)?;

        // Render Pass
        let render_area = vk::Rect2D::builder()
            .offset(vk::Offset2D::default())
            .extent(data.swapchain_extent);
        let color_clear_value = vk::ClearValue {
            color: vk::ClearColorValue {
                float32: [0.0, 0.0, 0.0, 1.0],
            },
        };
        let clear_values = &[color_clear_value];
        let info = vk::RenderPassBeginInfo::builder()
            .render_pass(data.render_pass)
            .framebuffer(data.framebuffers[i])
            .render_area(render_area)
            .clear_values(clear_values);

        let memory_barriers = vk::MemoryBarrier::builder()
            .src_access_mask(vk::AccessFlags::SHADER_WRITE)
            .dst_access_mask(vk::AccessFlags::VERTEX_ATTRIBUTE_READ);
        device.cmd_pipeline_barrier(
            *command_buffer,
            vk::PipelineStageFlags::COMPUTE_SHADER,
            vk::PipelineStageFlags::VERTEX_INPUT,
            vk::DependencyFlags::empty(),
            &[memory_barriers],
            &[] as &[BufferMemoryBarrier],
            &[] as &[ImageMemoryBarrier],
        );
        device.cmd_begin_render_pass(*command_buffer, &info, vk::SubpassContents::INLINE);
        {
            // Now draw the grid with its own pipeline
            device.cmd_bind_pipeline(
                *command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                data.grid_pipeline,
            );
            device.cmd_bind_descriptor_sets(
                *command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                data.pipeline_layout,
                0,
                &[data.descriptor_sets[i]],
                &[],
            );
            device.cmd_draw(*command_buffer, 4, 1, 0, 0);
        }

        {
            // main render pipeline
            device.cmd_bind_pipeline(
                *command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                data.pipeline,
            );
            // TODO : The render buffer should read from both buffer, not only one
            // if not, the render will show one pass out of two
            device.cmd_bind_vertex_buffers(*command_buffer, 0, &[data.compute_buffer_one], &[0]);
            device.cmd_bind_descriptor_sets(
                *command_buffer,
                vk::PipelineBindPoint::GRAPHICS,
                data.pipeline_layout,
                0,
                &[data.descriptor_sets[i]],
                &[],
            );
            let max_amount_drawned = 100;
            device.cmd_draw(*command_buffer, max_amount_drawned, 1, 0, 0);
        }
        device.cmd_end_render_pass(*command_buffer);

        device.cmd_pipeline_barrier(
            *command_buffer,
            vk::PipelineStageFlags::VERTEX_INPUT,
            vk::PipelineStageFlags::COMPUTE_SHADER,
            vk::DependencyFlags::empty(),
            &[] as &[MemoryBarrier],
            &[] as &[BufferMemoryBarrier],
            &[] as &[ImageMemoryBarrier],
        );

        {
            // Compute pipeline
            device.cmd_bind_pipeline(
                *command_buffer,
                vk::PipelineBindPoint::COMPUTE,
                data.compute_pipeline,
            );
            device.cmd_bind_descriptor_sets(
                *command_buffer,
                vk::PipelineBindPoint::COMPUTE,
                data.compute_pipeline_layout,
                0,
                &[data.compute_descriptor_set[i % 2]], // Swap buffer every frame
                &[],
            );
            device.cmd_dispatch(*command_buffer, 1, 1, 1);
            log::info!("recording dispatch for command buffer {i}");
        }
        device.end_command_buffer(*command_buffer)?;
    }

    Ok(())
}
