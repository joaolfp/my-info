use my_info::header::*;
use my_info::info::*;
use my_info::repo::*;

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
	Header::presentation();

	let user = match Header::show_field() {
		Ok(username) => username,
		Err(_) => {
			return Ok(());
		}
	};

	Info::response(user.clone()).await?;

	println!("--------------------------------- \n");
	println!("Repositories");

	Repo::response(user).await?;
	Ok(())
}
