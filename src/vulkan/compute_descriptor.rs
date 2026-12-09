use anyhow::Result;

use vulkanalia::prelude::v1_0::*;

use crate::vulkan::AppData;

pub unsafe fn create_compute_descriptor_set_layout(
    device: &Device,
    data: &mut AppData,
) -> Result<()> {
    let in_binding = vk::DescriptorSetLayoutBinding::builder()
        .binding(0)
        .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
        .descriptor_count(1)
        .stage_flags(vk::ShaderStageFlags::ALL);
    let out_binding = vk::DescriptorSetLayoutBinding::builder()
        .binding(1)
        .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
        .descriptor_count(1)
        .stage_flags(vk::ShaderStageFlags::ALL);
    let bindings = &[in_binding, out_binding];
    let info = vk::DescriptorSetLayoutCreateInfo::builder().bindings(bindings);

    data.compute_descriptor_set_layout = device.create_descriptor_set_layout(&info, None)?;

    Ok(())
}

pub unsafe fn create_compute_descriptor_pool(device: &Device, data: &mut AppData) -> Result<()> {
    let storage_size = vk::DescriptorPoolSize::builder()
        .type_(vk::DescriptorType::STORAGE_BUFFER)
        .descriptor_count(2 * 2); // 2 Bindings of 2 buffers (A->B | B->A)

    let pool_size = &[storage_size];
    let info = vk::DescriptorPoolCreateInfo::builder()
        .pool_sizes(pool_size)
        .max_sets(2); // There is 2 bindings

    data.compute_descriptor_pool = device.create_descriptor_pool(&info, None)?;

    Ok(())
}

// This needs the Descriptor Layout and Descriptor Pool for compute pipeline !
pub unsafe fn allocate_compute_descriptor_set(device: &Device, data: &mut AppData) -> Result<()> {
    let layouts = &[data.compute_descriptor_set_layout; 2];
    let info = vk::DescriptorSetAllocateInfo::builder()
        .descriptor_pool(data.compute_descriptor_pool)
        .set_layouts(layouts);

    data.compute_descriptor_set = device.allocate_descriptor_sets(&info)?;
    let compute_buffer_list = [data.compute_buffer_one, data.compute_buffer_two];
    for i in 0..2 {
        // Update: bind the in/out buffers
        let in_info = &[vk::DescriptorBufferInfo::builder()
            .buffer(compute_buffer_list[i])
            .offset(0)
            .range(vk::WHOLE_SIZE)];

        let out_info = &[vk::DescriptorBufferInfo::builder()
            .buffer(compute_buffer_list[1 - i])
            .offset(0)
            .range(vk::WHOLE_SIZE)];

        let in_write = vk::WriteDescriptorSet::builder()
            .dst_set(data.compute_descriptor_set[i])
            .dst_binding(0)
            .dst_array_element(0)
            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
            .buffer_info(in_info);

        let out_write = vk::WriteDescriptorSet::builder()
            .dst_set(data.compute_descriptor_set[i])
            .dst_binding(1)
            .dst_array_element(0)
            .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
            .buffer_info(out_info);
        device.update_descriptor_sets(&[in_write, out_write], &[] as &[vk::CopyDescriptorSet]);
    }

    Ok(())
}
