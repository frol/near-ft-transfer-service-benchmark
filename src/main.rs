use futures::StreamExt;

#[tokio::main]
async fn main() {
    let server_url = "http://127.0.0.1:3030";
    let user_id = "frol8.testnet";

    // Send multiple transfers rapidly
    let client = reqwest::Client::new();

    let start = std::time::Instant::now();

    let handles = futures::stream::iter((0..1000).into_iter())
        .map(async |i| {
            let i = i.clone();
            let client = client.clone();

            // async move {
            let transfer_request = serde_json::json!({
                "receiver_id": format!("user-{i}.{user_id}"),
                "amount": "1",
                "memo": format!("Batch transfer {i}"),
            });

            let resp = client
                .post(format!("{server_url}/transfer"))
                .json(&transfer_request)
                .send()
                .await;
            match resp {
                Ok(response) => {
                    dbg!(response.text().await.unwrap_or("ERRRO".to_string()))
                }
                e => {
                    dbg!(e);
                    "ERROR".into()
                }
            }
        })
        .buffer_unordered(100)
        .collect::<Vec<String>>()
        .await;

    dbg!(start.elapsed());
    dbg!(handles.len());

    // Wait for all requests to complete and capture transaction hashes
    // let mut tx_hashes = vec![];
    // for handle in handles {
    //     // let response = handle.await??;
    //     match handle.await {
    //         Ok(Ok(response)) => {
    //             dbg!(response.text().await?);
    //         }
    //         e => {
    //             dbg!(e);
    //         }
    //     }
    //     //assert_eq!(response.status(), 200);
    //     // let transfer_response: TransferResponse = response.json().await?;
    //     // eprintln!("Transfer response: tx_hash={}", transfer_response.tx_hash);
    //     // tx_hashes.push(transfer_response.tx_hash);
    // }

    // dbg!(start.elapsed());

    /*
        for i in 0..50 {
            // Wait for balance to update (up to 5 seconds)
            let user_id = ctx.user1.id();
            let final_balance = wait_for_balance(
                &ctx.ft_contract,
                &format!("user-{i}.{user_id}").parse().unwrap(),
                "10",
                Duration::from_secs(5),
            )
            .await?;
            assert_eq!(final_balance, "10");
        }

        dbg!(start.elapsed());
        Ok(())
    */
}
