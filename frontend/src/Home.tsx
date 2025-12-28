import { Link } from "react-router-dom";

export default function Home() {
  return (
    <div className="min-h-screen bg-base-200 flex flex-col items-center justify-center">
      <div className="card bg-base-100 shadow-xl">
        <div className="card-body items-center text-center">
          <h1 className="card-title text-4xl font-bold mb-4">Welcome</h1>
          <p className="text-base-content/70 mb-6">
            Rust + React Full-Stack Application
          </p>
          <div className="card-actions">
            <Link to="/users" className="btn btn-primary">
              View Users
            </Link>
          </div>
        </div>
      </div>
    </div>
  );
}
