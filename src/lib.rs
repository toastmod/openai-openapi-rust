mod generated;
pub use generated::*;

#[cfg(test)]
mod test {
    use std::error::Error;

    use crate::{
        CreateChatCompletionRequest, ChatCompletionRequestMessage, ChatCompletionRequestUserMessageContentPart, HttpClient,
    };

    #[tokio::test]
    async fn api_works() -> Result<(), Box<dyn Error>> {
        let client = HttpClient::new()
            .with_base_url("http://localhost:9931/v1")
            .with_max_response_body_bytes(8 * 1024 * 1024);
            // .with_api_key(std::env::var("API_KEY")?);

        let request = CreateChatCompletionRequest::new(vec![
            ChatCompletionRequestMessage::ChatCompletionRequestUserMessage(crate::ChatCompletionRequestUserMessage{
                content: crate::ChatCompletionRequestUserMessageContent::ChatCompletionRequestUserMessageContentPartArray(vec![
                    ChatCompletionRequestUserMessageContentPart::ChatCompletionRequestMessageContentPartText(crate::ChatCompletionRequestMessageContentPartText { 
                        prompt_cache_breakpoint: None, 
                        text: String::from("Hello!"), 
                        r#type: crate::ChatCompletionRequestMessageContentPartTextType::Text 
                    })
                ]), 
                name: None, 
                role: crate::ChatCompletionRequestUserMessageRole::User 
            })
        ], crate::ModelIdsShared::Custom(String::from("ggml-org/gemma-4-E2B-it-GGUF:Q8_0")));
        let resp = client.create_chat_completion(request).await?;
        println!("{:?}", resp);
        Ok(())
    }
}
