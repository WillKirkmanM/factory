#[derive(Debug)]
pub struct Car {
    pub make: String,
    pub model: String,
    pub year: u16,
    pub is_electric: bool,
    pub color: String,
}

// The Builder struct holds optional values for required fields 
// and concrete values for fields with defaults.
pub struct CarBuilder {
    make: Option<String>,
    model: Option<String>,
    year: Option<u16>,
    is_electric: bool,
    color: String, // Has a default
}

impl CarBuilder {
    /// Creates a new, empty Builder
    pub fn new() -> Self {
        CarBuilder {
            make: None,
            model: None,
            year: None,
            is_electric: false,
            color: "White".to_string(), // Default color
        }
    }

    pub fn make(mut self, make: impl Into<String>) -> Self {
        self.make = Some(make.into());
        self
    }

    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    pub fn year(mut self, year: u16) -> Self {
        self.year = Some(year);
        self
    }

    pub fn electric(mut self, is_electric: bool) -> Self {
        self.is_electric = is_electric;
        self
    }

    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = color.into();
        self
    }

    /// Consumes the builder and returns the constructed Car
    pub fn build(self) -> Result<Car, &'static str> {
        let make = self.make.ok_or("Car make is required")?;
        let model = self.model.ok_or("Car model is required")?;
        let year = self.year.ok_or("Car year is required")?;

        Ok(Car {
            make,
            model,
            year,
            is_electric: self.is_electric,
            color: self.color,
        })
    }
}

pub struct CarFactory;

impl CarFactory {
    /// Factory method returning a builder pre-configured for a sports car
    pub fn sports_car_builder() -> CarBuilder {
        CarBuilder::new()
            .make("Porsche")
            .model("911")
            .electric(false)
            // Note: Year and color are left up to the user to define
    }

    /// Factory method returning a builder pre-configured for a commuter EV
    pub fn commuter_ev_builder() -> CarBuilder {
        CarBuilder::new()
            .make("Nissan")
            .model("Leaf")
            .electric(true)
    }
}

fn main() {
    // 1. Using the Factory Builder for a sports car
    // The factory sets the make and model, we set the year and color.
    let my_sports_car = CarFactory::sports_car_builder()
        .year(2024)
        .color("Guards Red")
        .build()
        .expect("Failed to build sports car");

    println!("Sports Car: {:#?}", my_sports_car);

    // 2. Using the Factory Builder for a commuter EV
    // The factory sets the make, model, and electric status. 
    // We only set the year and rely on the Builder's default color (White).
    let my_commuter = CarFactory::commuter_ev_builder()
        .year(2023)
        .build()
        .expect("Failed to build commuter car");

    println!("Commuter EV: {:#?}", my_commuter);

    // 3. Handling missing required fields gracefully
    // Let's try to build a commuter without providing the required `year`.
    let invalid_car = CarFactory::commuter_ev_builder().build();
    
    match invalid_car {
        Ok(_) => println!("Successfully built a car!"),
        Err(e) => println!("Error building car: {}", e), // Will print "Car year is required"
    }
}