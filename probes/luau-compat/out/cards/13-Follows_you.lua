-- Made from this entity's Logic graph.

function update(self, dt)
    -- Every frame
    if ((2 < (gabe.distance(self, "#2" --[[Thing 2]])))) then
        gabe.walk_to(self, "#2" --[[Thing 2]], 1.5)
    else
        self.move = nil
    end
end
