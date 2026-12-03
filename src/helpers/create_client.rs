use kube::{Client, Config, config::KubeConfigOptions};

pub async fn create_client(
    context_name: &str,
) -> Result<Client, Box<dyn std::error::Error + Send + Sync>> {
    let options = KubeConfigOptions {
        context: Some(context_name.to_string()),
        ..Default::default()
    };

    let config = Config::from_kubeconfig(&options).await?;

    let client = Client::try_from(config)?;

    Ok(client)
}
