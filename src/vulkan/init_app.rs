use anyhow::{anyhow, Result};
use log::*;

use winit::window::Window;

use vulkanalia::prelude::v1_0::*;
// use vulkanalia::vk::InputChainStruct;
use vulkanalia::{window as vk_window, Version};

use std::collections::HashSet;

use crate::vulkan::app::{QueueFamilyIndices, SuitabilityError};
use crate::vulkan::AppData;

/// Whether the validation layers should be enabled.
const VALIDATION_ENABLED: bool = cfg!(debug_assertions); // TODO : Change this to true when the package is updated
/// The name of the validation layers.
const VALIDATION_LAYER: vk::ExtensionName =
    vk::ExtensionName::from_bytes(b"VK_LAYER_KHRONOS_validation");

const PORTABILITY_MACOS_VERSION: Version = Version::new(1, 3, 216);

const DEVICE_EXTENSIONS: &[vk::ExtensionName] = &[
    vk::KHR_SWAPCHAIN_EXTENSION.name,
    vk::EXT_ROBUSTNESS2_EXTENSION.name,
    vk::EXT_PIPELINE_ROBUSTNESS_EXTENSION.name,
    vk::KHR_SHADER_NON_SEMANTIC_INFO_EXTENSION.name,
];

pub unsafe fn create_instance(
    window: &Window,
    entry: &Entry,
    _data: &mut AppData,
) -> Result<Instance> {
    // Application Info

    let application_info = vk::ApplicationInfo::builder()
        .application_name(b"Vulkan Tutorial\0")
        .application_version(vk::make_version(1, 0, 0))
        .engine_name(b"No Engine\0")
        .engine_version(vk::make_version(1, 0, 0))
        .api_version(vk::make_version(1, 3, 0));

    // Layers

    let available_layers = entry
        .enumerate_instance_layer_properties()?
        .iter()
        .map(|l| l.layer_name)
        .collect::<HashSet<_>>();

    if VALIDATION_ENABLED && !available_layers.contains(&VALIDATION_LAYER) {
        return Err(anyhow!("Validation layer requested but not supported."));
    }

    let layers = if VALIDATION_ENABLED {
        vec![VALIDATION_LAYER.as_ptr()]
    } else {
        Vec::new()
    };

    // Extensions

    let mut extensions = vk_window::get_required_instance_extensions(window)
        .iter()
        .map(|e| e.as_ptr())
        .collect::<Vec<_>>();

    extensions.push(
        vk::KHR_GET_PHYSICAL_DEVICE_PROPERTIES2_EXTENSION
            .name
            .as_ptr(),
    );
    // Required by Vulkan SDK on macOS since 1.3.216.
    let flags = if cfg!(target_os = "macos") && entry.version()? >= PORTABILITY_MACOS_VERSION {
        info!("Enabling extensions for macOS portability.");
        extensions.push(vk::KHR_PORTABILITY_ENUMERATION_EXTENSION.name.as_ptr());
        vk::InstanceCreateFlags::ENUMERATE_PORTABILITY_KHR
    } else {
        vk::InstanceCreateFlags::empty()
    };

    if VALIDATION_ENABLED {
        extensions.push(vk::EXT_DEBUG_UTILS_EXTENSION.name.as_ptr());
    }

    // Create

    let info = vk::InstanceCreateInfo::builder()
        .application_info(&application_info)
        .enabled_layer_names(&layers)
        .enabled_extension_names(&extensions)
        .flags(flags);

    Ok(entry.create_instance(&info, None)?)
}

pub unsafe fn create_logical_device(
    entry: &Entry,
    instance: &Instance,
    data: &mut AppData,
) -> Result<Device> {
    let indices = QueueFamilyIndices::get(instance, data, data.physical_device)?;

    let mut unique_indices = HashSet::new();
    unique_indices.insert(indices.graphics);
    unique_indices.insert(indices.present);

    let queue_priorities = &[1.0];
    let queue_infos = unique_indices
        .iter()
        .map(|i| {
            vk::DeviceQueueCreateInfo::builder()
                .queue_family_index(*i)
                .queue_priorities(queue_priorities)
        })
        .collect::<Vec<_>>();

    let _layers = if VALIDATION_ENABLED {
        vec![VALIDATION_LAYER.as_ptr()]
    } else {
        vec![]
    };

    let mut extensions = DEVICE_EXTENSIONS
        .iter()
        .map(|n| n.as_ptr())
        .collect::<Vec<_>>();
    // Required by Vulkan SDK on macOS since 1.3.216.
    if cfg!(target_os = "macos") && entry.version()? >= PORTABILITY_MACOS_VERSION {
        extensions.push(vk::KHR_PORTABILITY_SUBSET_EXTENSION.name.as_ptr());
    }
    let feature1 = vk::PhysicalDeviceFeatures::builder()
        .geometry_shader(true)
        .vertex_pipeline_stores_and_atomics(true)
        .fragment_stores_and_atomics(true);
    let mut features12 = vk::PhysicalDeviceVulkan12Features::builder().timeline_semaphore(true);
    let mut robustness2_feature =
        vk::PhysicalDeviceRobustness2FeaturesEXT::builder().null_descriptor(true);
    let mut pipeline_robustness_feature =
        vk::PhysicalDevicePipelineRobustnessFeatures::builder().pipeline_robustness(true);
    let mut features2 = vk::PhysicalDeviceFeatures2::builder()
        .features(feature1)
        .push_next(&mut pipeline_robustness_feature)
        .push_next(&mut robustness2_feature);

    let mut info = vk::DeviceCreateInfo::builder()
        .queue_create_infos(&queue_infos)
        .enabled_extension_names(&extensions)
        .push_next(&mut features2)
        .push_next(&mut features12);
    info.enabled_layer_count = 0;

    let device = instance.create_device(data.physical_device, &info, None)?;
    data.graphics_queue = device.get_device_queue(indices.graphics, 0);
    data.present_queue = device.get_device_queue(indices.present, 0);

    Ok(device)
}

pub unsafe fn check_physical_device_extensions(
    instance: &Instance,
    physical_device: vk::PhysicalDevice,
) -> Result<()> {
    let extensions = instance
        .enumerate_device_extension_properties(physical_device, None)?
        .iter()
        .map(|e| e.extension_name)
        .collect::<HashSet<_>>();
    if DEVICE_EXTENSIONS.iter().all(|e| extensions.contains(e)) {
        Ok(())
    } else {
        let missing_extensions = DEVICE_EXTENSIONS
            .iter()
            .filter(|e| !extensions.contains(e))
            .collect::<Vec<_>>();
        Err(anyhow!(SuitabilityError(format!(
            "Missing required device extensions.{:?}",
            missing_extensions
        ))))
    }
}
