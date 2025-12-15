use nfs_map::render_speedy::render_map;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    render_map()?;

    Ok(())
}
