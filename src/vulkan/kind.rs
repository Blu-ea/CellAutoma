use vulkanalia::prelude::v1_0::*;

struct _VkApp {
    instance: vk::Instance,
    device: vk::Device, // We use `vk::Physical_Device` to create this one
}
